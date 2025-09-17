use core::{DbResult, DbError, PageType, PAGE_SIZE};

#[derive(Debug)]
pub struct Page {
    pub id: u32,
    pub page_type: PageType,
    pub data: Vec<u8>,
}

impl Page {
    pub fn new(id: u32, page_type: PageType) -> Self {
        let mut data = vec![0; PAGE_SIZE];
        data[0] = page_type as u8;

        Self {
            id,
            page_type,
            data,
        }
    }

    pub fn from_bytes(id: u32, data: Vec<u8>) -> DbResult<Self> {
        if data.len() != PAGE_SIZE {
            return Err(DbError::InvalidPageSize);
        }

        let page_type = if !data.is_empty() {
            PageType::from(data[0])
        } else {
            PageType::HeaderPage
        };

        Ok(Self {
            id,
            page_type,
            data,
        })
    }

    pub fn to_bytes(&self) -> &[u8] {
        &self.data
    }
}