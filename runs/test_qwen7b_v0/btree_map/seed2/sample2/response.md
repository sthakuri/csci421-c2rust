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
        if self.node.is_none() {
            self.node = Some(n_node);
        } else {
            self.node.as_mut().unwrap().add_node(n_node);
        }
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: Vec::new(),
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
            self.node = Some(Node::delete_node(node, calc_key_hash(key, key_len), key.clone(), key_len).unwrap_or_else(|| Arc::new(Node::new_node(Vec::new(), 0, Vec::new(), 0))));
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
        if let Some(node) = self.node.take() {
            node.free_node();
        }
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let mut p_key = [0u8; BTREE_KEY_SIZE];
        p_key[..min_size(BTREE_KEY_SIZE, key.len())].copy_from_slice(&key[..min_size(BTREE_KEY_SIZE, key.len())]);
        Arc::new(Self {
            key_hash: calc_key_hash(&key, key_len),
            p_key,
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
            if self.key_len == n_node.key_len && self.p_key == n_node.p_key {
                self.value = n_node.value;
            } else {
                if self.child_left.is_none() {
                    self.child_left = Some(n_node);
                } else {
                    self.child_left.as_mut().unwrap().add_node(n_node);
                }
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
    }
    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        if key_hash < root.key_hash {
            if let Some(mut left_child) = root.child_left.take() {
                root.child_left = Node::delete_node(&mut left_child, key_hash, key, key_len);
                if let Some(left_child) = root.child_left {
                    root.child_left = Some(Arc::new(left_child));
                }
                Some(root.clone())
            } else {
                Some(root.clone())
            }
        } else if key_hash > root.key_hash {
            if let Some(mut right_child) = root.child_right.take() {
                root.child_right = Node::delete_node(&mut right_child, key_hash, key, key_len);
                if let Some(right_child) = root.child_right {
                    root.child_right = Some(Arc::new(right_child));
                }
                Some(root.clone())
            } else {
                Some(root.clone())
            }
        } else {
            if root.key_len == key_len && root.p_key == key {
                if root.child_left.is_none() {
                    if let Some(right_child) = root.child_right.take() {
                        return Some(Arc::new(right_child));
                    } else {
                        return None;
                    }
                } else if root.child_right.is_none() {
                    if let Some(left_child) = root.child_left.take() {
                        return Some(Arc::new(left_child));
                    } else {
                        return None;
                    }
                } else {
                    if let Some(mut right_child) = root.child_right.take() {
                        let mut min_right = right_child.clone();
                        while min_right.child_left.is_some() {
                            if let Some(left_child) = min_right.child_left.take() {
                                min_right.child_left = Some(Arc::new(left_child));
                            }
                        }
                        let temp = root.clone();
                        root.key_hash = min_right.key_hash;
                        root.p_key.copy_from_slice(&min_right.p_key);
                        root.key_len = min_right.key_len;
                        root.value = min_right.value.clone();
                        root.child_left = Some(temp.child_left.take().unwrap());
                        root.child_right = Some(min_right.child_right.take().unwrap());

                        root.child_right = Node::delete_node(&mut root.child_right.unwrap(), root.key_hash, root.p_key.to_vec(), root.key_len);
                        Some(root.clone())
                    } else {
                        None
                    }
                }
            } else {
                if let Some(mut left_child) = root.child_left.take() {
                    root.child_left = Node::delete_node(&mut left_child, key_hash, key, key_len);
                    if let Some(left_child) = root.child_left {
                        root.child_left = Some(Arc::new(left_child));
                    }
                    Some(root.clone())
                } else {
                    Some(root.clone())
                }
            }
        }
    }
    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.get_node_count()) + self.child_right.as_ref().map_or(0, |right| right.get_node_count())
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
        }
        if list.len >= list.cap {
            return;
        }
        list.entries.push(Entry {
            key: BTreeKey {
                key: self.p_key.to_vec(),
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
        if self.key_hash == key_hash {
            if self.key_len == key_len && self.p_key == key {
                return Some(self.value.clone());
            }
        }
        if key_hash > self.key_hash {
            if let Some(ref child_right) = self.child_right {
                return child_right.find_value(key_hash, key, key_len);
            }
        }
        if let Some(ref child_left) = self.child_left {
            return child_left.find_value(key_hash, key, key_len);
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
    let mut key_sum: u32 = 0;
    for (i, byte) in key.iter().take(key_len).enumerate() {
        key_sum = key_sum % u32::MAX;
        key_sum += ((byte * (i as u32 + 1)) % u32::MAX) as u32;
    }
    key_sum
}
pub fn btree_malloc<T: Any>(_size: usize) -> T {
    unimplemented!()
}
// Not needed in Rust, but we can implement it
pub fn btree_free<T: Any>(_ptr: &T) {
    unimplemented!()
}
```