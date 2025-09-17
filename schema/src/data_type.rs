use core::DbError;

#[derive(Debug, Clone, PartialEq)]
pub enum DataType {
    Integer,    // 64-bit 정수
    Text,       // UTF-8 문자열  
    Real,       // 64-bit 부동소수점
    Blob,       // 바이너리 데이터
}

impl DataType {
    // 문자열에서 데이터 타입 파싱 (SQL에서 사용)
    pub fn from_str(s: &str) -> Result<Self, DbError> {
        match s.to_uppercase().as_str() {
            "INTEGER" | "INT" => Ok(DataType::Integer),
            "TEXT" | "VARCHAR" | "STRING" => Ok(DataType::Text),
            "REAL" | "FLOAT" | "DOUBLE" => Ok(DataType::Real),
            "BLOB" => Ok(DataType::Blob),
            _ => Err(DbError::CorruptedHeader), // TODO: 더 적절한 에러 타입 추가
        }
    }

    // 데이터 타입을 문자열로 변환
    pub fn to_string(&self) -> String {
        match self {
            DataType::Integer => "INTEGER".to_string(),
            DataType::Text => "TEXT".to_string(),
            DataType::Real => "REAL".to_string(),
            DataType::Blob => "BLOB".to_string(),
        }
    }

    // 이 타입의 기본값 크기 (바이트)
    pub fn default_size(&self) -> usize {
        match self {
            DataType::Integer => 8,  // i64
            DataType::Real => 8,     // f64
            DataType::Text => 0,     // 가변 길이
            DataType::Blob => 0,     // 가변 길이
        }
    }

    // 고정 크기 타입인지 확인
    pub fn is_fixed_size(&self) -> bool {
        match self {
            DataType::Integer | DataType::Real => true,
            DataType::Text | DataType::Blob => false,
        }
    }
}

// 직렬화를 위한 타입 ID
impl DataType {
    pub fn type_id(&self) -> u8 {
        match self {
            DataType::Integer => 1,
            DataType::Text => 2,
            DataType::Real => 3,
            DataType::Blob => 4,
        }
    }

    pub fn from_type_id(id: u8) -> Result<Self, DbError> {
        match id {
            1 => Ok(DataType::Integer),
            2 => Ok(DataType::Text),
            3 => Ok(DataType::Real),
            4 => Ok(DataType::Blob),
            _ => Err(DbError::CorruptedHeader),
        }
    }
}