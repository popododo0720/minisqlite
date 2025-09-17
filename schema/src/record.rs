use core::{DbResult, DbError};
use crate::value::Value;
use crate::table::TableSchema;

#[derive(Debug, Clone)]
pub struct Record {
    pub values: Vec<Value>,
}

impl Record {
    pub fn new(values: Vec<Value>) -> Self {
        Self { values }
    }

    // 빈 레코드 생성
    pub fn empty() -> Self {
        Self { values: Vec::new() }
    }

    // 값 추가
    pub fn add_value(mut self, value: Value) -> Self {
        self.values.push(value);
        self
    }

    // 특정 인덱스의 값 가져오기
    pub fn get_value(&self, index: usize) -> Option<&Value> {
        self.values.get(index)
    }

    // 특정 인덱스의 값 설정
    pub fn set_value(&mut self, index: usize, value: Value) -> DbResult<()> {
        if index >= self.values.len() {
            return Err(DbError::CorruptedHeader); // TODO: 더 적절한 에러
        }
        self.values[index] = value;
        Ok(())
    }

    // 컬럼 개수
    pub fn column_count(&self) -> usize {
        self.values.len()
    }

    // 스키마와 비교해서 검증
    pub fn validate_against_schema(&self, schema: &TableSchema) -> DbResult<()> {
        schema.validate_row(&self.values)
    }

    // PRIMARY KEY 값 추출 (첫 번째 PRIMARY KEY 컬럼의 값)
    pub fn primary_key_value(&self, schema: &TableSchema) -> DbResult<&Value> {
        if let Some(pk_column) = schema.primary_key_column() {
            if let Some(index) = schema.find_column_index(&pk_column.name) {
                return Ok(&self.values[index]);
            }
        }
        Err(DbError::CorruptedHeader) // PRIMARY KEY가 없음
    }

    // 레코드를 바이트로 직렬화
    pub fn serialize(&self) -> Vec<u8> {
        let mut bytes = Vec::new();

        // 컬럼 개수 저장 (4바이트)
        bytes.extend_from_slice(&(self.values.len() as u32).to_le_bytes());

        // 각 값 직렬화
        for value in &self.values {
            let value_bytes = value.serialize();
            // 값의 크기 저장 (4바이트) + 값 데이터
            bytes.extend_from_slice(&(value_bytes.len() as u32).to_le_bytes());
            bytes.extend_from_slice(&value_bytes);
        }

        bytes
    }

    // 바이트에서 레코드 복원
    pub fn deserialize(bytes: &[u8]) -> DbResult<Self> {
        let mut offset = 0;

        // 컬럼 개수 읽기
        if bytes.len() < 4 {
            return Err(DbError::CorruptedHeader);
        }
        let column_count = u32::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
        ]) as usize;
        offset += 4;

        let mut values = Vec::new();

        // 각 값 복원
        for _ in 0..column_count {
            // 값 크기 읽기
            if bytes.len() < offset + 4 {
                return Err(DbError::CorruptedHeader);
            }
            let value_size = u32::from_le_bytes([
                bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
            ]) as usize;
            offset += 4;

            // 값 데이터 읽기
            if bytes.len() < offset + value_size {
                return Err(DbError::CorruptedHeader);
            }
            let value_bytes = &bytes[offset..offset + value_size];
            let (value, _) = Value::deserialize(value_bytes)?;
            values.push(value);
            offset += value_size;
        }

        Ok(Self { values })
    }

    // 디버깅용: 레코드를 사람이 읽기 쉬운 형태로 출력
    pub fn display(&self, schema: &TableSchema) -> String {
        let mut parts = Vec::new();
        
        for (i, value) in self.values.iter().enumerate() {
            let column_name = schema.columns.get(i)
                .map(|col| col.name.as_str())
                .unwrap_or("?");
                
            let value_str = match value {
                Value::Integer(n) => n.to_string(),
                Value::Text(s) => format!("'{}'", s),
                Value::Real(f) => f.to_string(),
                Value::Blob(data) => format!("BLOB({} bytes)", data.len()),
                Value::Null => "NULL".to_string(),
            };
            
            parts.push(format!("{}: {}", column_name, value_str));
        }
        
        format!("{{{}}}", parts.join(", "))
    }
}

// 편의를 위한 매크로스타일 생성자들
impl Record {
    // 정수들로 레코드 생성
    pub fn from_integers(values: Vec<i64>) -> Self {
        let values = values.into_iter().map(Value::Integer).collect();
        Self { values }
    }

    // 혼합 타입으로 레코드 생성 (매크로 대신 함수로)
    pub fn from_mixed(values: Vec<Value>) -> Self {
        Self { values }
    }
}
