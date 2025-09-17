use core::{DbResult, DbError, PageType, PAGE_SIZE};
use crate::page::Page;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write, Seek, SeekFrom};

pub struct Database {
    file: File,
    page_count: u32,
}

impl Database {
    pub fn create(path: &str) -> DbResult<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;

        let header_page = Page::new(0, PageType::HeaderPage);
        file.write_all(header_page.to_bytes())?;
        
        Ok(Self {
            file,
            page_count: 1,
        })
    }

    pub fn open_or_create(path: &str) -> DbResult<Self> {
        if std::path::Path::new(path).exists() {
            let mut file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(path)?;

            // 파일 크기로부터 페이지 수 계산
            let file_size = file.seek(SeekFrom::End(0))?;
            let page_count = (file_size / PAGE_SIZE as u64) as u32;
            
            println!("   파일 크기: {} 바이트, 계산된 페이지 수: {}", file_size, page_count);

            Ok(Self {
                file,
                page_count,
            })
        } else {
            let mut file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(path)?;

            let header_page = Page::new(0, PageType::HeaderPage);
            file.write_all(header_page.to_bytes())?;
            
            Ok(Self {
                file,
                page_count: 1,
            })
        }
    }

    pub fn open(path: &str) -> DbResult<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;

        let file_size = file.seek(SeekFrom::End(0))?;
        let page_count = (file_size / PAGE_SIZE as u64) as u32;

        Ok(Self {
            file,
            page_count,
        })
    }

    pub fn read_page(&mut self, page_id: u32) -> DbResult<Page> {
        println!("   페이지 {} 읽기 시도 (총 {} 페이지)", page_id, self.page_count);
        
        if page_id >= self.page_count {
            return Err(DbError::PageNotFound(page_id));
        }

        let offset = (page_id as u64) * (PAGE_SIZE as u64);
        self.file.seek(SeekFrom::Start(offset))?;

        let mut buffer = vec![0; PAGE_SIZE];
        self.file.read_exact(&mut buffer)?;

        Page::from_bytes(page_id, buffer)
    }

    pub fn write_page(&mut self, page: &Page) -> DbResult<()> {
        let offset = (page.id as u64) * (PAGE_SIZE as u64);
        self.file.seek(SeekFrom::Start(offset))?;
        self.file.write_all(page.to_bytes())?;
        
        if page.id >= self.page_count {
            self.page_count = page.id + 1;
        }
        
        Ok(())
    }
}
