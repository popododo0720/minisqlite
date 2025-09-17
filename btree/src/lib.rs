pub mod node;
pub mod btree;

pub use btree::BTree;
pub use node::{BTreeNode, NodeType};

// Btree 설정 상수
pub const MAX_KEYS_PER_NODE: usize = 100; // 최대키개수
pub const MIN_KEYS_PER_NODE: usize = MAX_KEYS_PER_NODE / 2; // 최소키개수