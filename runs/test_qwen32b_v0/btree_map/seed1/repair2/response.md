To fix the compilation errors, we need to address the issues related to mutability and ownership in Rust, especially when dealing with `Arc<Node>`. We'll make sure that we properly handle `Arc<Node>` references and ensure that we don't attempt to mutate data behind an `Arc` directly. Instead, we will clone the `Arc` and modify the inner data if necessary.

Here is the corrected version of the `src/btree.rs` file:

### FILE: src/btree.rs
```rust
use std::sync::{Arc, RwLock};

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
    pub child_left: Option<Arc<RwLock<Node>>>,
    pub child_right: Option<Arc<RwLock<Node>>>,
}

pub struct BTree {
    pub node: Option<Arc<RwLock<Node>>>,
}

impl BTree {
    pub fn new_btree() -> Self {
        BTree { node: None }
    }

    pub fn add_entry(&mut self, key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) {
        let n_node = Node::new_node(key, key_len, value, value_len);
        match &mut self.node {
            Some(node) => node.write().unwrap().add_node(n_node),
            None => self.node = Some(n_node),
        }
    }

    pub fn list_entries(&self) -> EntryList {
        let cap = self.get_entry_count();
        let mut list = EntryList {
            entries: Vec::with_capacity(cap),
            len: 0,
            cap,
        };
        if let Some(node) = &self.node {
            node.read().unwrap().list_node_entries(&mut list);
        }
        list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(node) = &mut self.node {
            let key_hash = calc_key_hash(key, key_len);
            *node = Node::delete_node(node.clone(), key_hash, key.clone(), key_len);
        }
    }

    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.read().unwrap().get_node_count())
    }

    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        let key_hash = calc_key_hash(key, key_len);
        self.node.as_ref().and_then(|node| node.read().unwrap().find_value(key_hash, key.clone(), key_len))
    }

    pub fn free_tree(&mut self) {
        self.node.take(); // Drop the Arc<Node>, which will recursively drop the whole tree
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<RwLock<Self>> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        let mut p_key = [0; BTREE_KEY_SIZE];
        p_key[..key_len].copy_from_slice(&key[..key_len]);

        Arc::new(RwLock::new(Node {
            key_hash: calc_key_hash(&key, key_len),
            p_key,
            key_len,
            value: Value {
                value,
                len: value_len,
            },
            child_left: None,
            child_right: None,
        }))
    }

    pub fn add_node(&mut self, n_node: Arc<RwLock<Node>>) {
        if n_node.read().unwrap().key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
            } else {
                self.child_right.as_ref().unwrap().write().unwrap().add_node(n_node);
            }
        } else if n_node.read().unwrap().key_hash == self.key_hash {
            if self.p_key[..self.key_len] == n_node.read().unwrap().p_key[..n_node.read().unwrap().key_len] {
                self.value = n_node.read().unwrap().value.clone();
            }
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
            } else {
                self.child_left.as_ref().unwrap().write().unwrap().add_node(n_node);
            }
        }
    }

    pub fn free_node(&mut self) {
        // In Rust, dropping the Arc will automatically free the memory when the reference count reaches zero
    }

    pub fn delete_node(mut root: Arc<RwLock<Node>>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Arc<RwLock<Node>> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        let mut root_write = root.write().unwrap();
        if root_write.key_hash > key_hash {
            if let Some(left) = root_write.child_left.take() {
                root_write.child_left = Some(Node::delete_node(left, key_hash, key.clone(), key_len));
            }
        } else if root_write.key_hash < key_hash {
            if let Some(right) = root_write.child_right.take() {
                root_write.child_right = Some(Node::delete_node(right, key_hash, key.clone(), key_len));
            }
        } else {
            if root_write.p_key[..root_write.key_len] == key[..key_len] {
                if root_write.child_left.is_none() {
                    return root_write.child_right.take().unwrap_or_else(|| Arc::new(RwLock::new(Node::new_node(Vec::new(), 0, Vec::new(), 0))));
                } else if root_write.child_right.is_none() {
                    return root_write.child_left.take().unwrap_or_else(|| Arc::new(RwLock::new(Node::new_node(Vec::new(), 0, Vec::new(), 0))));
                } else {
                    let mut right = root_write.child_right.take().unwrap();
                    let mut left = root_write.child_left.take().unwrap();

                    let mut temp = right.clone();
                    while let Some(left_child) = temp.read().unwrap().child_left.as_ref() {
                        temp = left_child.clone();
                    }

                    let temp_read = temp.read().unwrap();
                    root_write.key_hash = temp_read.key_hash;
                    root_write.p_key.copy_from_slice(&temp_read.p_key);
                    root_write.key_len = temp_read.key_len;
                    root_write.value = temp_read.value.clone();

                    right.write().unwrap().child_left = Some(left);
                    root_write.child_right = Some(Node::delete_node(right, temp_read.key_hash, temp_read.p_key.to_vec(), temp_read.key_len));
                }
            }
        }
        root
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.read().unwrap().get_node_count()) +
            self.child_right.as_ref().map_or(0, |right| right.read().unwrap().get_node_count())
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(left) = &self.child_left {
            left.read().unwrap().list_node_entries(list);
        }

        if list.len < list.cap {
            list.entries.push(Entry {
                key: BTreeKey {
                    key: self.p_key[..self.key_len].to_vec(),
                    len: self.key_len,
                },
                value: self.value.clone(),
            });
            list.len += 1;
        }

        if let Some(right) = &self.child_right {
            right.read().unwrap().list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        if self.key_hash == key_hash && self.p_key[..self.key_len] == key[..key_len] {
            return Some(self.value.clone());
        }

        if key_hash > self.key_hash {
            self.child_right.as_ref().and_then(|right| right.read().unwrap().find_value(key_hash, key, key_len))
        } else {
            self.child_left.as_ref().and_then(|left| left.read().unwrap().find_value(key_hash, key, key_len))
        }
    }
}

pub fn min_size(a: usize, b: usize) -> usize {
    if a < b { a } else { b }
}

pub fn calc_key_hash(key: &Vec<u8>, key_len: usize) -> u32 {
    let key_len = min_size(BTREE_KEY_SIZE, key_len);
    let mut key_sum: u32 = 0;
    for (i, &byte) in key.iter().take(key_len).enumerate() {
        key_sum = (key_sum % u32::MAX) + ((byte as u32 * (i as u32 + 1)) % u32::MAX);
    }
    key_sum
}

pub fn btree_malloc<T>() -> T {
    unimplemented!() // Not needed in Rust, as memory management is handled by the allocator
}

// Not needed in Rust, but we can implement it
pub fn btree_free<T>(_t: &T) {
    unimplemented!() // Not needed in Rust, as memory management is handled by the allocator
}
```

This version uses `RwLock` to allow concurrent read access and exclusive write access to the nodes, ensuring that the data is safe to modify. This should resolve the compilation errors and maintain the behavior of the original C code.