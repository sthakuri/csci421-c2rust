### FILE: src/btree.rs
```rust
use std::collections::HashMap;
use std::sync::Arc;
use std::any::Any;
use std::mem;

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
        if let Some(ref mut node) = self.node {
            node.add_node(n_node);
        } else {
            self.node = Some(n_node);
        }
    }

    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: Vec::with_capacity(self.get_entry_count()),
            len: 0,
            cap: self.get_entry_count(),
        };

        if let Some(ref node) = self.node {
            node.list_node_entries(&mut list);
        }

        list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            self.node = Some(Node::delete_node(node, calc_key_hash(key, key_len), key.clone(), key_len).unwrap_or_else(|| Arc::new(Node::new_node(vec![0; BTREE_KEY_SIZE], 0, vec![0; 0], 0))));
        }
    }

    pub fn get_entry_count(&self) -> usize {
        if let Some(ref node) = self.node {
            node.get_node_count()
        } else {
            0
        }
    }

    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        if let Some(ref node) = self.node {
            node.find_value(calc_key_hash(key, key_len), key.clone(), key_len)
        } else {
            None
        }
    }

    pub fn free_tree(&mut self) {
        if let Some(ref node) = self.node {
            node.free_node();
        }
        self.node = None;
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        Arc::new(Self {
            key_hash: calc_key_hash(&key, key_len),
            p_key: {
                let mut p_key = [0; BTREE_KEY_SIZE];
                for i in 0..min_size(BTREE_KEY_SIZE, key_len) {
                    p_key[i] = key[i];
                }
                p_key
            },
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
            } else {
                self.child_right.as_mut().unwrap().add_node(n_node);
            }
        } else if n_node.key_hash == self.key_hash {
            if self.p_key[..n_node.key_len] == n_node.p_key[..n_node.key_len] {
                self.value = n_node.value.clone();
                return;
            }
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
            } else {
                self.child_left.as_mut().unwrap().add_node(n_node);
            }
        }
    }

    pub fn free_node(&mut self) {
        if let Some(child_left) = self.child_left.take() {
            child_left.free_node();
        }
        if let Some(child_right) = self.child_right.take() {
            child_right.free_node();
        }
        mem::forget(self);
    }

    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        if root.key_hash == key_hash && root.p_key[..key_len] == key[..key_len] {
            if root.child_left.is_none() {
                return root.child_right.take();
            } else if root.child_right.is_none() {
                return root.child_left.take();
            } else {
                let mut successor = root.child_right.as_ref().unwrap().clone();
                while successor.child_left.is_some() {
                    successor = successor.child_left.as_ref().unwrap().clone();
                }

                root.key_hash = successor.key_hash;
                for i in 0..min_size(BTREE_KEY_SIZE, successor.key_len) {
                    root.p_key[i] = successor.p_key[i];
                }
                root.key_len = successor.key_len;
                root.value = successor.value.clone();

                root.child_right = Node::delete_node(&mut root.child_right.unwrap(), successor.key_hash, successor.p_key.to_vec(), successor.key_len);
            }
        } else if root.key_hash < key_hash {
            root.child_right = Node::delete_node(&mut root.child_right.unwrap(), key_hash, key.clone(), key_len);
        } else {
            root.child_left = Node::delete_node(&mut root.child_left.unwrap(), key_hash, key.clone(), key_len);
        }

        Some(Arc::clone(root))
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map(|node| node.get_node_count()).unwrap_or(0) + self.child_right.as_ref().map(|node| node.get_node_count()).unwrap_or(0)
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
        }

        if list.entries.len() >= list.cap {
            return;
        }

        list.entries.push(Entry {
            key: BTreeKey {
                key: self.p_key.iter().cloned().take(self.key_len).collect(),
                len: self.key_len,
            },
            value: self.value.clone(),
        });
        list.len += 1;

        if let Some(ref child_right) = self.child_right {
            child_right.list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && self.p_key[..key_len] == key[..key_len] {
            return Some(self.value.clone());
        }

        if self.key_hash < key_hash {
            if let Some(ref child_right) = self.child_right {
                return child_right.find_value(key_hash, key.clone(), key_len);
            }
        } else {
            if let Some(ref child_left) = self.child_left {
                return child_left.find_value(key_hash, key.clone(), key_len);
            }
        }

        None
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
    for i in 0..min_size(BTREE_KEY_SIZE, key_len) {
        key_sum = key_sum % u32::MAX;
        key_sum += (key[i] * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}

pub fn btree_malloc<T: Any>(size: usize) -> T {
    let ptr = Box::into_raw(Box::new(0u8));
    unsafe { *(ptr as *mut T) }
}

pub fn btree_free<T: Any>(ptr: &T) {
    drop(unsafe { Box::<T>::from_raw(ptr as *const T as *mut T) });
}
```