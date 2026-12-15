### FILE: src/btree.rs
```rust
use std::collections::HashMap;
use std::sync::Arc;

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
        let n_node = Node::new_node(key, key_len, value, value_len);
        if let Some(ref mut node) = self.node {
            node.add_node(n_node);
        } else {
            self.node = Some(n_node);
        }
    }

    pub fn list_entries(&self) -> EntryList {
        let cap = self.get_entry_count();
        let mut list = EntryList {
            entries: Vec::with_capacity(cap),
            len: 0,
            cap,
        };
        if let Some(ref node) = self.node {
            node.list_node_entries(&mut list);
        }
        list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            let key_hash = calc_key_hash(key, key_len);
            self.node = Node::delete_node(node, key_hash, key.clone(), key_len);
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
            let key_hash = calc_key_hash(key, key_len);
            node.find_value(key_hash, key.clone(), key_len)
        } else {
            None
        }
    }

    pub fn free_tree(&mut self) {
        self.node.take(); // Dropping Arc<Node> will automatically free it
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        let mut p_key = [0; BTREE_KEY_SIZE];
        p_key[..key_len].copy_from_slice(&key[..key_len]);
        Arc::new(Node {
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
                if let Some(ref mut right) = self.child_right {
                    right.add_node(n_node);
                }
            }
        } else if n_node.key_hash == self.key_hash {
            if self.p_key[..self.key_len] == n_node.p_key[..n_node.key_len] {
                self.value = n_node.value.clone();
            } else {
                if self.child_left.is_none() {
                    self.child_left = Some(n_node);
                } else {
                    if let Some(ref mut left) = self.child_left {
                        left.add_node(n_node);
                    }
                }
            }
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
            } else {
                if let Some(ref mut left) = self.child_left {
                    left.add_node(n_node);
                }
            }
        }
    }

    pub fn free_node(&mut self) {
        // In Rust, dropping the Arc will automatically free the memory
    }

    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        let mut new_root = Arc::clone(root);

        if key_hash < new_root.key_hash {
            if let Some(ref mut left) = new_root.child_left {
                new_root.child_left = Node::delete_node(left, key_hash, key.clone(), key_len);
            }
        } else if key_hash > new_root.key_hash {
            if let Some(ref mut right) = new_root.child_right {
                new_root.child_right = Node::delete_node(right, key_hash, key.clone(), key_len);
            }
        } else {
            if new_root.p_key[..new_root.key_len] == key[..key_len] {
                if new_root.child_left.is_none() {
                    return new_root.child_right.take();
                } else if new_root.child_right.is_none() {
                    return new_root.child_left.take();
                }

                let mut right = Arc::clone(new_root.child_right.as_ref().unwrap());
                let mut temp = Arc::clone(&right);
                while let Some(ref left) = temp.child_left {
                    temp = Arc::clone(left);
                }

                new_root.key_hash = temp.key_hash;
                new_root.p_key.copy_from_slice(&temp.p_key);
                new_root.key_len = temp.key_len;
                new_root.value = temp.value.clone();

                new_root.child_right = Node::delete_node(new_root.child_right.as_mut().unwrap(), temp.key_hash, temp.p_key.to_vec(), temp.key_len);
            }
        }

        Some(new_root)
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.get_node_count()) + self.child_right.as_ref().map_or(0, |right| right.get_node_count())
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if list.len >= list.cap {
            return;
        }
        if let Some(ref left) = self.child_left {
            left.list_node_entries(list);
        }

        let entry = Entry {
            key: BTreeKey {
                key: self.p_key.to_vec(),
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
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        if self.key_hash == key_hash && self.p_key[..self.key_len] == key[..key_len] {
            Some(self.value.clone())
        } else if key_hash > self.key_hash {
            if let Some(ref right) = self.child_right {
                return right.find_value(key_hash, key, key_len);
            }
        } else {
            if let Some(ref left) = self.child_left {
                return left.find_value(key_hash, key, key_len);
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
    let key_len = min_size(BTREE_KEY_SIZE, key_len);
    let mut key_sum = 0;
    for (i, &byte) in key.iter().enumerate().take(key_len) {
        key_sum = key_sum % u32::MAX;
        key_sum += (byte as u32 * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}

pub fn btree_malloc<T: Any>(_: usize) -> T {
    unimplemented!() // Not needed in Rust, as memory management is handled by the allocator
}

// Not needed in Rust, but we can implement it
pub fn btree_free<T: Any>(_: &T) {
    // No-op in Rust, as memory is automatically managed
}
```

This translation maintains the structure and logic of the original C code while adapting it to Rust's idioms and safety guarantees. The use of `Arc<Node>` ensures that nodes can be shared and safely dropped when no longer needed, avoiding manual memory management.