### FILE: src/btree.rs
```rust
use std::collections::HashMap;
use std::sync::Arc;
use std::any::Any;
pub const BTREE_KEY_SIZE: usize = 10;
#[derive(Clone)]
pub struct BTreeKey {
    pub key: Vec<u8>,
    pub len: usize,
}
#[derive(Clone)]
pub struct Value {
    pub value: Vec<u8>,
    pub len: usize,
}
pub struct Entry {
    pub key: BTreeKey,
    pub value: Value,
}
pub struct EntryList {
    pub entries: Vec<Entry>,
    pub len: usize,
    pub cap: usize,
}
pub struct Node {
    pub key_hash: u32,
    pub p_key: [u8; BTREE_KEY_SIZE],
    pub key_len: usize,
    pub value: Value,
    pub child_left: Option<Arc<Node>>,
    pub child_right: Option<Arc<Node>>,
}
pub struct BTree {
    pub node: Option<Arc<Node>>,
}
impl BTree {
    pub fn new_btree() -> Self {
        BTree { node: None }
    }
    pub fn add_entry(&mut self, key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) {
        let n_node = Node::new_node(key.clone(), key_len, value.clone(), value_len);
        if let Some(ref mut root) = self.node {
            root.add_node(n_node);
        } else {
            self.node = Some(n_node);
        }
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: Vec::new(),
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(ref root) = self.node {
            root.list_node_entries(&mut list);
        }
        list
    }
    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut root) = self.node {
            self.node = Node::delete_node(root, calc_key_hash(key, key_len), key.clone(), key_len);
        }
    }
    pub fn get_entry_count(&self) -> usize {
        if let Some(ref root) = self.node {
            root.get_node_count()
        } else {
            0
        }
    }
    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        if let Some(ref root) = self.node {
            root.find_value(calc_key_hash(key, key_len), key.clone(), key_len)
        } else {
            None
        }
    }
    pub fn free_tree(&mut self) {
        self.node.take(); // This will free the tree automatically when the last reference is dropped
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        Arc::new(Self {
            key_hash: calc_key_hash(&key, key_len),
            p_key: [0; BTREE_KEY_SIZE], // Initialize with zeros for simplicity
            key_len,
            value: Value {
                value,
                len: value_len,
            },
            child_left: None,
            child_right: None,
        })
    }
    pub fn add_node(&mut self, n_node: Arc<Node>) {
        if n_node.key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
                return;
            }
            self.child_right.as_mut().unwrap().add_node(n_node);
            return;
        }

        if self.key_hash == n_node.key_hash && self.p_key[..self.key_len] == n_node.p_key[..n_node.key_len] {
            self.value = n_node.value.clone();
            return;
        }
        
        if self.child_left.is_none() {
            self.child_left = Some(n_node);
            return;
        }

        self.child_left.as_mut().unwrap().add_node(n_node);
        return;
    }
    pub fn free_node(&mut self) {
        if let Some(left) = self.child_left.take() {
            left.free_node();
        }
        if let Some(right) = self.child_right.take() {
            right.free_node();
        }
        // No need to explicitly call free here, as Arc handles memory management
    }
    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        if root.key_hash == key_hash && root.p_key[..root.key_len] == key[..key_len] {
            if root.child_left.is_none() {
                return root.child_right.take();
            } else if root.child_right.is_none() {
                return root.child_left.take();
            }

            let mut min_node = root.child_right.as_ref().unwrap().clone();
            while min_node.child_left.is_some() {
                min_node = min_node.child_left.as_ref().unwrap().clone();
            }

            root.key_hash = min_node.key_hash;
            root.p_key.copy_from_slice(&min_node.p_key);
            root.key_len = min_node.key_len;
            root.value = min_node.value.clone();

            root.child_right = Node::delete_node(&mut root.child_right.as_mut().unwrap(), min_node.key_hash, min_node.p_key.to_vec(), min_node.key_len);
        } else if root.key_hash > key_hash {
            root.child_left = Node::delete_node(&mut root.child_left.as_mut().unwrap(), key_hash, key.clone(), key_len);
        } else {
            root.child_right = Node::delete_node(&mut root.child_right.as_mut().unwrap(), key_hash, key.clone(), key_len);
        }

        Some(root.clone())
    }
    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.get_node_count()) + self.child_right.as_ref().map_or(0, |right| right.get_node_count())
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref left) = self.child_left {
            left.list_node_entries(list);
        }

        if list.len >= list.cap {
            return;
        }

        let entry = Entry {
            key: BTreeKey {
                key: self.p_key[..self.key_len].to_vec(),
                len: self.key_len,
            },
            value: self.value.clone(),
        };

        list.entries.push(entry);
        list.len += 1;

        if let Some(ref right) = self.child_right {
            right.list_node_entries(list);
        }
    }
    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && self.p_key[..self.key_len] == key[..key_len] {
            Some(self.value.clone())
        } else if self.key_hash > key_hash {
            self.child_right.as_ref().and_then(|right| right.find_value(key_hash, key, key_len))
        } else {
            self.child_left.as_ref().and_then(|left| left.find_value(key_hash, key, key_len))
        }
    }
}
pub fn min_size(a: usize, b: usize) -> usize {
    if a < b {
        a
    } else {
        b
    }
}
pub fn calc_key_hash(key: &Vec<u8>, key_len: usize) -> u32 {
    let mut key_sum = 0;
    for (i, &byte) in key.iter().take(key_len).enumerate() {
        key_sum = key_sum % u32::MAX;
        key_sum += (byte as u32 * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}
pub fn btree_malloc<T: Any>(size: usize) -> T {
    unsafe {
        let ptr = libc::malloc(size as _) as *mut T;
        assert!(!ptr.is_null());
        std::mem::transmute(ptr)
    }
}
// Not needed in Rust, but we can implement it
pub fn btree_free<T: Any>(_: &T) {}
```