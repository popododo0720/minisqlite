use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Invalid page size")]
    InvalidPageSize,
    
    #[error("Database header is corrupted")]
    CorruptedHeader,
    
    #[error("Page {0} not found")]
    PageNotFound(u32),
}

pub type DbResult<T> = Result<T, DbError>;

pub const PAGE_SIZE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PageType {
    HeaderPage = 0,
    TableLeafPage = 1,
    TableInteriorPage = 2,
    IndexLeafPage = 3,
    IndexInteriorPage = 4,
}

impl From<u8> for PageType {
    fn from(value: u8) -> Self {
        match value {
            0 => PageType::HeaderPage,
            1 => PageType::TableLeafPage,
            2 => PageType::TableInteriorPage,
            3 => PageType::IndexLeafPage,
            4 => PageType::IndexInteriorPage,
            _ => PageType::HeaderPage,
        }
    }
}