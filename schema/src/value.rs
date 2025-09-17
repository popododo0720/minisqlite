use core::{DbResult, DbError};

use crate::data_type::DataType;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i64),
    Text(String),
    Real(f64),
    Blob(Vec<u8>),
    Null,
}

impl Value {
    // 값의 데이터 타입 반환
    pub fn data_type(&self) -> Option<DataType> {
        match self {
            Value::Integer(_) => Some(DataType::Integer),
            Value::Text(_) => Some(DataType::Text),
            Value::Real(_) => Some(DataType::Real),
            Value::Blob(_) => Some(DataType::Blob),
            Value::Null => None, // NULL은 타입이 없음
        }
    }

    // 값이 주어진 타입과 호환되는지 확인
    pub fn is_compatible_with(&self, data_type: &DataType) -> bool {
        match (self, data_type) {
            (Value::Null, _) => true, // NULL은 모든 타입과 호환
            (Value::Integer(_), DataType::Integer) => true,
            (Value::Text(_), DataType::Text) => true,
            (Value::Real(_), DataType::Real) => true,
            (Value::Blob(_), DataType::Blob) => true,
            _ => false,
        }
    }

    // 값을 바이트로 직렬화
    pub fn serialize(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        
        // 타입 ID 저장 (1바이트)
        let type_id = match self {
            Value::Integer(_) => 1,
            Value::Text(_) => 2,
            Value::Real(_) => 3,
            Value::Blob(_) => 4,
            Value::Null => 0,
        };
        bytes.push(type_id);

        // 값 데이터 저장
        match self {
            Value::Integer(n) => {
                bytes.extend_from_slice(&n.to_le_bytes());
            }
            Value::Text(s) => {
                let str_bytes = s.as_bytes();
                // 길이 저장 (4바이트) + 문자열 데이터
                bytes.extend_from_slice(&(str_bytes.len() as u32).to_le_bytes());
                bytes.extend_from_slice(str_bytes);
            }
            Value::Real(f) => {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            Value::Blob(data) => {
                // 길이 저장 (4바이트) + 바이너리 데이터
                bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
                bytes.extend_from_slice(data);
            }
            Value::Null => {
                // NULL은 타입 ID만 저장
            }
        }

        bytes
    }

    // 바이트에서 값 복원
    pub fn deserialize(bytes: &[u8]) -> DbResult<(Value, usize)> {
        if bytes.is_empty() {
            return Err(DbError::CorruptedHeader);
        }

        let type_id = bytes[0];
        let mut offset = 1;

        let value = match type_id {
            0 => Value::Null,
            1 => {
                // Integer
                if bytes.len() < offset + 8 {
                    return Err(DbError::CorruptedHeader);
                }
                let n = i64::from_le_bytes([
                    bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
                    bytes[offset+4], bytes[offset+5], bytes[offset+6], bytes[offset+7],
                ]);
                offset += 8;
                Value::Integer(n)
            }
            2 => {
                // Text
                if bytes.len() < offset + 4 {
                    return Err(DbError::CorruptedHeader);
                }
                let len = u32::from_le_bytes([
                    bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
                ]) as usize;
                offset += 4;

                if bytes.len() < offset + len {
                    return Err(DbError::CorruptedHeader);
                }
                let s = String::from_utf8(bytes[offset..offset+len].to_vec())
                    .map_err(|_| DbError::CorruptedHeader)?;
                offset += len;
                Value::Text(s)
            }
            3 => {
                // Real
                if bytes.len() < offset + 8 {
                    return Err(DbError::CorruptedHeader);
                }
                let f = f64::from_le_bytes([
                    bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
                    bytes[offset+4], bytes[offset+5], bytes[offset+6], bytes[offset+7],
                ]);
                offset += 8;
                Value::Real(f)
            }
            4 => {
                // Blob
                if bytes.len() < offset + 4 {
                    return Err(DbError::CorruptedHeader);
                }
                let len = u32::from_le_bytes([
                    bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3],
                ]) as usize;
                offset += 4;

                if bytes.len() < offset + len {
                    return Err(DbError::CorruptedHeader);
                }
                let data = bytes[offset..offset+len].to_vec();
                offset += len;
                Value::Blob(data)
            }
            _ => return Err(DbError::CorruptedHeader),
        };

        Ok((value, offset))
    }
}
