use core::{DbResult, DbError};
use storage::Database;
use crate::node::{BTreeNode, NodeType};

pub struct BTree {
    root_page_id: u32,
}

impl BTree {
    pub fn new(db: &mut Database, root_page_id: u32) -> DbResult<Self> {
        let root_node = BTreeNode::new_leaf();
        let root_page = root_node.to_page(root_page_id)?;
        db.write_page(&root_page)?;

        Ok(Self { root_page_id })
    }

    // 기존 B-tree 열기 또는 새로 생성
    pub fn open_or_create(db: &mut Database, root_page_id: u32) -> DbResult<Self> {
        // 페이지가 이미 존재하는지 확인
        match db.read_page(root_page_id) {
            Ok(_) => {
                // 기존 페이지가 있으면 그대로 사용
                Ok(Self { root_page_id })
            }
            Err(_) => {
                // 페이지가 없으면 새로 생성
                let root_node = BTreeNode::new_leaf();
                let root_page = root_node.to_page(root_page_id)?;
                db.write_page(&root_page)?;
                Ok(Self { root_page_id })
            }
        }
    }

    // 기존 정수 삽입 (호환성 유지)
    pub fn insert(&self, db: &mut Database, key: i32, value: i32) -> DbResult<()> {
        let root_page = db.read_page(self.root_page_id)?;
        let mut root_node = BTreeNode::from_page(&root_page)?;

        if root_node.node_type != NodeType::Leaf {
            return Err(DbError::CorruptedHeader);
        }

        let insert_pos = root_node.keys.binary_search(&key)
            .unwrap_or_else(|pos| pos);

        root_node.keys.insert(insert_pos, key);
        root_node.values.insert(insert_pos, value);
        root_node.key_count += 1;

        let updated_page = root_node.to_page(self.root_page_id)?;
        db.write_page(&updated_page)?;

        Ok(())
    }

    // 새로운 메서드: 레코드 데이터 삽입
    pub fn insert_record(&self, db: &mut Database, key: i32, record_data: Vec<u8>) -> DbResult<()> {
        let root_page = db.read_page(self.root_page_id)?;
        let mut root_node = BTreeNode::from_page(&root_page)?;

        if root_node.node_type != NodeType::Leaf {
            return Err(DbError::CorruptedHeader);
        }

        // 중복 키 체크
        if root_node.keys.binary_search(&key).is_ok() {
            return Err(DbError::CorruptedHeader); // 이미 존재하는 키
        }

        // 페이지 크기 체크 (간단한 구현)
        let estimated_size = 4 + 4 + record_data.len(); // 키 + 크기 + 데이터
        let current_size: usize = root_node.keys.len() * 8 + 
                                 root_node.data_records.iter().map(|r| r.len()).sum::<usize>();
        
        if current_size + estimated_size > 3000 { // 페이지 크기 여유 고려
            println!("⚠️  페이지가 가득 참 (페이지 분할 기능 필요)");
            return Err(DbError::InvalidPageSize);
        }

        // 레코드 삽입
        root_node.insert_record(key, record_data);

        let updated_page = root_node.to_page(self.root_page_id)?;
        db.write_page(&updated_page)?;

        Ok(())
    }

    // 기존 정수 검색 (호환성 유지)
    pub fn search(&self, db: &mut Database, key: i32) -> DbResult<Option<i32>> {
        let root_page = db.read_page(self.root_page_id)?;
        let root_node = BTreeNode::from_page(&root_page)?;

        if root_node.node_type != NodeType::Leaf {
            return Err(DbError::CorruptedHeader);
        }

        match root_node.keys.binary_search(&key) {
            Ok(index) => Ok(Some(root_node.values[index])),
            Err(_) => Ok(None),
        }
    }

    // 새로운 메서드: 레코드 데이터 검색
    pub fn search_record(&self, db: &mut Database, key: i32) -> DbResult<Option<Vec<u8>>> {
        let root_page = db.read_page(self.root_page_id)?;
        let root_node = BTreeNode::from_page(&root_page)?;

        if root_node.node_type != NodeType::Leaf {
            return Err(DbError::CorruptedHeader);
        }

        if let Some(record_data) = root_node.search_record(key) {
            Ok(Some(record_data.clone()))
        } else {
            Ok(None)
        }
    }

    // 모든 레코드 조회 (새로운 메서드)
    pub fn get_all_records(&self, db: &mut Database) -> DbResult<Vec<(i32, Vec<u8>)>> {
        let root_page = db.read_page(self.root_page_id)?;
        let root_node = BTreeNode::from_page(&root_page)?;

        if root_node.node_type != NodeType::Leaf {
            return Err(DbError::CorruptedHeader);
        }

        let mut records = Vec::new();
        for (i, &key) in root_node.keys.iter().enumerate() {
            if let Some(record_data) = root_node.data_records.get(i) {
                records.push((key, record_data.clone()));
            }
        }

        Ok(records)
    }

    // 기존 디버깅 메서드 (호환성 유지)
    pub fn print_all(&self, db: &mut Database) -> DbResult<()> {
        let root_page = db.read_page(self.root_page_id)?;
        let root_node = BTreeNode::from_page(&root_page)?;

        println!("B-tree contents:");
        for (i, &key) in root_node.keys.iter().enumerate() {
            if i < root_node.values.len() {
                println!("  {} -> {}", key, root_node.values[i]);
            }
        }

        Ok(())
    }

    // 새로운 디버깅 메서드: 레코드들 표시
    pub fn print_all_records(&self, db: &mut Database) -> DbResult<()> {
        let records = self.get_all_records(db)?;
        
        if records.is_empty() {
            println!("   (레코드 없음)");
        } else {
            for (key, record_data) in records {
                println!("   키 {}: {} 바이트 레코드", key, record_data.len());
            }
        }

        Ok(())
    }
}
