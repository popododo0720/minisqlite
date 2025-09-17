use core::{DbResult, DbError, PageType, PAGE_SIZE};
use storage::Page;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NodeType {
    Leaf,
    Interior,
}

#[derive(Debug)]
pub struct BTreeNode {
    pub node_type: NodeType,
    pub key_count: u16,
    pub keys: Vec<i32>,           // 키들
    pub values: Vec<i32>,         // Leaf: 정수 값들 (기존)
    pub data_records: Vec<Vec<u8>>, // Leaf: 바이너리 레코드들 (새로 추가)
    pub children: Vec<u32>,       // Interior: 자식 페이지들
}

impl BTreeNode {
    pub fn new_leaf() -> Self {
        Self {
            node_type: NodeType::Leaf,
            key_count: 0,
            keys: Vec::new(),
            values: Vec::new(),
            data_records: Vec::new(), // 새로 추가
            children: Vec::new(),
        }
    }

    pub fn new_interior() -> Self {
        Self {
            node_type: NodeType::Interior,
            key_count: 0,
            keys: Vec::new(),
            values: Vec::new(),
            data_records: Vec::new(),
            children: Vec::new(),
        }
    }

    // 레코드 데이터와 함께 키-값 삽입
    pub fn insert_record(&mut self, key: i32, record_data: Vec<u8>) {
        // 정렬된 위치 찾기
        let insert_pos = self.keys.binary_search(&key).unwrap_or_else(|pos| pos);
        
        self.keys.insert(insert_pos, key);
        self.values.insert(insert_pos, record_data.len() as i32); // 크기 저장
        self.data_records.insert(insert_pos, record_data); // 실제 데이터 저장
        self.key_count += 1;
    }

    // 키로 레코드 데이터 검색
    pub fn search_record(&self, key: i32) -> Option<&Vec<u8>> {
        if let Ok(index) = self.keys.binary_search(&key) {
            self.data_records.get(index)
        } else {
            None
        }
    }

    // 페이지로부터 노드 복원 (확장된 버전)
    pub fn from_page(page: &Page) -> DbResult<Self> {
        if page.data.len() < 4 {
            return Err(DbError::CorruptedHeader);
        }

        let node_type = match page.data[1] {
            0 => NodeType::Leaf,
            1 => NodeType::Interior,
            _ => return Err(DbError::CorruptedHeader),
        };

        let key_count = u16::from_le_bytes([page.data[2], page.data[3]]);

        let mut keys = Vec::new();
        let mut values = Vec::new();
        let mut data_records = Vec::new();
        let mut children = Vec::new();

        let mut offset = 4;

        // 키들 읽기
        for _ in 0..key_count {
            if offset + 4 > page.data.len() {
                return Err(DbError::CorruptedHeader);
            }
            let key = i32::from_le_bytes([
                page.data[offset], page.data[offset + 1],
                page.data[offset + 2], page.data[offset + 3],
            ]);
            keys.push(key);
            offset += 4;
        }

        if node_type == NodeType::Leaf {
            // Leaf 노드: 값 크기들 읽기
            for _ in 0..key_count {
                if offset + 4 > page.data.len() {
                    return Err(DbError::CorruptedHeader);
                }
                let value = i32::from_le_bytes([
                    page.data[offset], page.data[offset + 1],
                    page.data[offset + 2], page.data[offset + 3],
                ]);
                values.push(value);
                offset += 4;
            }

            // 실제 레코드 데이터들 읽기
            for &size in &values {
                if offset + (size as usize) > page.data.len() {
                    // 페이지 크기 초과 시 빈 데이터로 처리
                    data_records.push(Vec::new());
                } else {
                    let record_data = page.data[offset..offset + (size as usize)].to_vec();
                    data_records.push(record_data);
                    offset += size as usize;
                }
            }
        } else {
            // Interior 노드: 자식 페이지 ID들 읽기
            for _ in 0..=key_count {
                if offset + 4 > page.data.len() {
                    return Err(DbError::CorruptedHeader);
                }
                let child_id = u32::from_le_bytes([
                    page.data[offset], page.data[offset + 1],
                    page.data[offset + 2], page.data[offset + 3],
                ]);
                children.push(child_id);
                offset += 4;
            }
        }

        Ok(Self {
            node_type,
            key_count,
            keys,
            values,
            data_records,
            children,
        })
    }

    // 노드를 페이지에 저장 (확장된 버전)
    pub fn to_page(&self, page_id: u32) -> DbResult<Page> {
        let page_type = match self.node_type {
            NodeType::Leaf => PageType::TableLeafPage,
            NodeType::Interior => PageType::TableInteriorPage,
        };

        let mut page = Page::new(page_id, page_type);
        
        // 노드 타입 저장
        page.data[1] = match self.node_type {
            NodeType::Leaf => 0,
            NodeType::Interior => 1,
        };

        // 키 개수 저장
        let key_count_bytes = self.key_count.to_le_bytes();
        page.data[2] = key_count_bytes[0];
        page.data[3] = key_count_bytes[1];

        let mut offset = 4;

        // 키들 저장
        for &key in &self.keys {
            if offset + 4 > page.data.len() {
                return Err(DbError::InvalidPageSize);
            }
            let key_bytes = key.to_le_bytes();
            page.data[offset..offset + 4].copy_from_slice(&key_bytes);
            offset += 4;
        }

        if self.node_type == NodeType::Leaf {
            // 값 크기들 저장
            for &value in &self.values {
                if offset + 4 > page.data.len() {
                    return Err(DbError::InvalidPageSize);
                }
                let value_bytes = value.to_le_bytes();
                page.data[offset..offset + 4].copy_from_slice(&value_bytes);
                offset += 4;
            }

            // 실제 레코드 데이터들 저장
            for record_data in &self.data_records {
                if offset + record_data.len() > page.data.len() {
                    // 페이지 크기 초과시 저장 중단 (실제로는 페이지 분할 필요)
                    break;
                }
                page.data[offset..offset + record_data.len()].copy_from_slice(record_data);
                offset += record_data.len();
            }
        } else {
            // 자식 페이지 ID들 저장
            for &child_id in &self.children {
                if offset + 4 > page.data.len() {
                    return Err(DbError::InvalidPageSize);
                }
                let child_bytes = child_id.to_le_bytes();
                page.data[offset..offset + 4].copy_from_slice(&child_bytes);
                offset += 4;
            }
        }

        Ok(page)
    }
}
