use btree::{BTree, BTreeNode, NodeType};
use storage::Database;
use core::PageType;

#[test]
fn test_btree_node_serialization() {
    // 새 Leaf 노드 생성
    let mut node = BTreeNode::new_leaf();
    node.keys.push(10);
    node.keys.push(20);
    node.values.push(100);
    node.values.push(200);
    node.key_count = 2;
    
    // 페이지로 변환
    let page = node.to_page(1).unwrap();
    assert_eq!(page.page_type, PageType::TableLeafPage);
    
    // 다시 노드로 복원
    let restored = BTreeNode::from_page(&page).unwrap();
    assert_eq!(restored.node_type, NodeType::Leaf);
    assert_eq!(restored.key_count, 2);
    assert_eq!(restored.keys, vec![10, 20]);
    assert_eq!(restored.values, vec![100, 200]);
}

#[test]
fn test_btree_insert_and_search() {
    let db_path = "test_btree.db";
    let mut db = Database::create(db_path).unwrap();
    
    // B-tree 생성
    let btree = BTree::new(&mut db, 1).unwrap();
    
    // 삽입 테스트
    btree.insert(&mut db, 5, 50).unwrap();
    btree.insert(&mut db, 10, 100).unwrap();
    btree.insert(&mut db, 3, 30).unwrap();
    
    // 검색 테스트
    assert_eq!(btree.search(&mut db, 5).unwrap(), Some(50));
    assert_eq!(btree.search(&mut db, 10).unwrap(), Some(100));
    assert_eq!(btree.search(&mut db, 3).unwrap(), Some(30));
    assert_eq!(btree.search(&mut db, 99).unwrap(), None);
    
    std::fs::remove_file(db_path).ok();
}

#[test]
fn test_btree_ordering() {
    let db_path = "test_btree_order.db";
    let mut db = Database::create(db_path).unwrap();
    
    let btree = BTree::new(&mut db, 1).unwrap();
    
    // 순서대로 넣지 않고 삽입
    btree.insert(&mut db, 50, 500).unwrap();
    btree.insert(&mut db, 10, 100).unwrap();
    btree.insert(&mut db, 30, 300).unwrap();
    btree.insert(&mut db, 20, 200).unwrap();
    
    // 루트 노드 직접 확인
    let root_page = db.read_page(1).unwrap();
    let root_node = BTreeNode::from_page(&root_page).unwrap();
    
    // 키들이 정렬되어 있는지 확인
    assert_eq!(root_node.keys, vec![10, 20, 30, 50]);
    assert_eq!(root_node.values, vec![100, 200, 300, 500]);
    
    std::fs::remove_file(db_path).ok();
}