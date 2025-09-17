use core::{DbResult, DbError};
use crate::data_type::DataType;
use crate::value::Value;

#[derive(Debug, Clone)]
pub struct Column {
    pub name: String,
    pub data_type: DataType,
    pub is_primary_key: bool,
    pub is_not_null: bool,
}

impl Column {
    pub fn new(name: String, data_type: DataType) -> Self {
        Self {
            name,
            data_type,
            is_primary_key: false,
            is_not_null: false,
        }
    }

    pub fn primary_key(mut self) -> Self {
        self.is_primary_key = true;
        self.is_not_null = true; // PRIMARY KEY는 자동으로 NOT NULL
        self
    }

    pub fn not_null(mut self) -> Self {
        self.is_not_null = true;
        self
    }

    // 값이 이 컬럼의 제약조건을 만족하는지 확인
    pub fn validate_value(&self, value: &Value) -> DbResult<()> {
        // NOT NULL 체크
        if self.is_not_null && matches!(value, Value::Null) {
            return Err(DbError::CorruptedHeader); // TODO: 더 적절한 에러
        }

        // 타입 호환성 체크
        if !matches!(value, Value::Null) && !value.is_compatible_with(&self.data_type) {
            return Err(DbError::CorruptedHeader); // TODO: 타입 에러
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct TableSchema {
    pub name: String,
    pub columns: Vec<Column>,
}

impl TableSchema {
    pub fn new(name: String) -> Self {
        Self {
            name,
            columns: Vec::new(),
        }
    }

    pub fn add_column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    // 컬럼 이름으로 인덱스 찾기
    pub fn find_column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|col| col.name == name)
    }

    // PRIMARY KEY 컬럼 찾기
    pub fn primary_key_column(&self) -> Option<&Column> {
        self.columns.iter().find(|col| col.is_primary_key)
    }

    // 컬럼 개수
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    // 행 데이터가 이 스키마에 맞는지 검증
    pub fn validate_row(&self, values: &[Value]) -> DbResult<()> {
        if values.len() != self.columns.len() {
            return Err(DbError::CorruptedHeader); // TODO: 컬럼 수 불일치 에러
        }

        for (column, value) in self.columns.iter().zip(values.iter()) {
            column.validate_value(value)?;
        }

        Ok(())
    }

    // 스키마를 바이트로 직렬화 (메타데이터 저장용)
    pub fn serialize(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        // 테이블 이름 저장
        let name_bytes = self.name.as_bytes();
        bytes.extend_from_slice(&(name_bytes.len() as u32).to_le_bytes());
        bytes.extend_from_slice(name_bytes);

        // 컬럼 개수 저장
        bytes.extend_from_slice(&(self.columns.len() as u32).to_le_bytes());

        // 각 컬럼 정보 저장
        for column in &self.columns {
            // 컬럼 이름
            let col_name_bytes = column.name.as_bytes();
            bytes.extend_from_slice(&(col_name_bytes.len() as u32).to_le_bytes());
            bytes.extend_from_slice(col_name_bytes);

            // 데이터 타입
            bytes.push(column.data_type.type_id());

            // 플래그들
            let mut flags = 0u8;
            if column.is_primary_key { flags |= 0x01; }
            if column.is_not_null { flags |= 0x02; }
            bytes.push(flags);
        }

        bytes
    }

    // 바이트에서 스키마 복원
    pub fn deserialize(bytes: &[u8]) -> DbResult<Self> {
        let mut offset = 0;

        // 테이블 이름 읽기
        if bytes.len() < offset + 4 {
            return Err(DbError::CorruptedHeader);
        }
        let name_len = u32::from_le_bytes([
            bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
        ]) as usize;
        offset += 4;

        if bytes.len() < offset + name_len {
            return Err(DbError::CorruptedHeader);
        }
        let name = String::from_utf8(bytes[offset..offset+name_len].to_vec())
            .map_err(|_| DbError::CorruptedHeader)?;
        offset += name_len;

        // 컬럼 개수 읽기
        if bytes.len() < offset + 4 {
            return Err(DbError::CorruptedHeader);
        }
        let column_count = u32::from_le_bytes([
            bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
        ]) as usize;
        offset += 4;

        let mut columns = Vec::new();

        // 각 컬럼 정보 읽기
        for _ in 0..column_count {
            // 컬럼 이름
            if bytes.len() < offset + 4 {
                return Err(DbError::CorruptedHeader);
            }
            let col_name_len = u32::from_le_bytes([
                bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
            ]) as usize;
            offset += 4;

            if bytes.len() < offset + col_name_len {
                return Err(DbError::CorruptedHeader);
            }
            let col_name = String::from_utf8(bytes[offset..offset+col_name_len].to_vec())
                .map_err(|_| DbError::CorruptedHeader)?;
            offset += col_name_len;

            // 데이터 타입
            if bytes.len() <= offset {
                return Err(DbError::CorruptedHeader);
            }
            let data_type = DataType::from_type_id(bytes[offset])?;
            offset += 1;

            // 플래그들
            if bytes.len() <= offset {
                return Err(DbError::CorruptedHeader);
            }
            let flags = bytes[offset];
            offset += 1;

            let mut column = Column::new(col_name, data_type);
            if flags & 0x01 != 0 { column.is_primary_key = true; }
            if flags & 0x02 != 0 { column.is_not_null = true; }

            columns.push(column);
        }

        Ok(Self { name, columns })
    }
}
