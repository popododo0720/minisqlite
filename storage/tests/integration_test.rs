use storage::{Database, Page};
use core::{PageType, PAGE_SIZE};

#[test]
fn test_database_create_and_read() {
    let db_path = "test_storage.db";

    let mut db = Database::create(db_path).unwrap();
    let header = db.read_page(0).unwrap();

    assert_eq!(header.id, 0);
    assert_eq!(header.page_type, PageType::HeaderPage);

    std::fs::remove_file(db_path).ok();
}

#[test]
fn test_page_write_and_read() {
    let db_path = "test_page_rw.db";
    let mut db = Database::create(db_path).unwrap();

    let mut test_page = Page::new(1, PageType::TableLeafPage);
    let test_data = b"Hello Test!";
    test_page.data[10..10+test_data.len()].copy_from_slice(test_data);
    
    db.write_page(&test_page).unwrap();
    let read_page = db.read_page(1).unwrap();
    let read_data = &read_page.data[10..10+test_data.len()];
    
    assert_eq!(read_data, test_data);
    
    std::fs::remove_file(db_path).ok();
}