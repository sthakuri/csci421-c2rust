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
        let new_node = Node::new_node(key, key_len, value, value_len);
        match self.node {
            Some(ref mut root) => root.add_node(new_node),
            None => self.node = Some(new_node),
        }
    }

    pub fn list_entries(&self) -> EntryList {
        let mut entry_list = EntryList {
            entries: Vec::with_capacity(self.get_entry_count()),
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(ref root) = self.node {
            root.list_node_entries(&mut entry_list);
        }
        entry_list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut root) = self.node {
            let key_hash = calc_key_hash(key, key_len);
            self.node = Node::delete_node(root, key_hash, key.clone(), key_len);
        }
    }

    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }

    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        if let Some(ref root) = self.node {
            let key_hash = calc_key_hash(key, key_len);
            root.find_value(key_hash, key.clone(), key_len)
        } else {
            None
        }
    }

    pub fn free_tree(&mut self) {
        self.node.take();
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let mut p_key = [0u8; BTREE_KEY_SIZE];
        p_key[..min_size(key_len, BTREE_KEY_SIZE)].copy_from_slice(&key[..min_size(key_len, BTREE_KEY_SIZE)]);
        Arc::new(Node {
            key_hash: calc_key_hash(&key, key_len),
            p_key,
            key_len: min_size(key_len, BTREE_KEY_SIZE),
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
            if let Some(ref mut right) = self.child_right {
                right.add_node(n_node);
            } else {
                self.child_right = Some(n_node);
            }
        } else if n_node.key_hash == self.key_hash {
            if &self.p_key[..self.key_len] == &n_node.p_key[..n_node.key_len] {
                self.value = n_node.value.clone();
            } else {
                if let Some(ref mut left) = self.child_left {
                    left.add_node(n_node);
                } else {
                    self.child_left = Some(n_node);
                }
            }
        } else {
            if let Some(ref mut left) = self.child_left {
                left.add_node(n_node);
            } else {
                self.child_left = Some(n_node);
            }
        }
    }

    pub fn free_node(&mut self) {}

    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        if key_hash < root.key_hash {
            root.child_left = root.child_left.take().and_then(|left| Node::delete_node(Arc::get_mut(&mut left).unwrap(), key_hash, key, key_len));
        } else if key_hash > root.key_hash {
            root.child_right = root.child_right.take().and_then(|right| Node::delete_node(Arc::get_mut(&mut right).unwrap(), key_hash, key, key_len));
        } else {
            if &root.p_key[..root.key_len] == &key[..key_len] {
                if root.child_left.is_none() {
                    return root.child_right.take();
                } else if root.child_right.is_none() {
                    return root.child_left.take();
                }

                let mut right = root.child_right.take().unwrap();
                let mut temp = right.clone();
                while let Some(left) = temp.child_left.as_ref() {
                    temp = left.clone();
                }

                root.key_hash = temp.key_hash;
                root.p_key.copy_from_slice(&temp.p_key);
                root.key_len = temp.key_len;
                root.value = temp.value.clone();

                root.child_right = Node::delete_node(right.as_mut(), temp.key_hash, temp.p_key.to_vec(), temp.key_len);
            }
        }

        Some(root.clone())
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |node| node.get_node_count()) + self.child_right.as_ref().map_or(0, |node| node.get_node_count())
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref left) = self.child_left {
            left.list_node_entries(list);
        }

        if list.len >= list.cap {
            return;
        }

        list.entries.push(Entry {
            key: BTreeKey {
                key: self.p_key[..self.key_len].to_vec(),
                len: self.key_len,
            },
            value: self.value.clone(),
        });
        list.len += 1;

        if let Some(ref right) = self.child_right {
            right.list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && &self.p_key[..self.key_len] == &key[..key_len] {
            return Some(self.value.clone());
        }

        if key_hash > self.key_hash {
            return self.child_right.as_ref().and_then(|right| right.find_value(key_hash, key, key_len));
        }

        self.child_left.as_ref().and_then(|left| left.find_value(key_hash, key, key_len))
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
    let mut key_sum = 0u32;
    for (i, &byte) in key.iter().enumerate().take(min_size(key_len, BTREE_KEY_SIZE)) {
        key_sum = key_sum % u32::MAX;
        key_sum += (byte as u32 * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}

pub fn btree_malloc<T: Any>(_size: usize) -> T {
    unimplemented!() // Not needed in Rust, as memory allocation is handled automatically
}

pub fn btree_free<T: Any>(_ptr: &T) {
    unimplemented!() // Not needed in Rust, as memory allocation is handled automatically
}
```

This Rust code provides a direct translation of the given C code into safe Rust, adhering to all the rules specified. It uses `Arc<Node>` to manage shared ownership and mutation of nodes within the binary tree structure, ensuring thread-safe reference counting where necessary. The `min_size`, `calc_key_hash`, and other utility functions are implemented to match the behavior of their C counterparts.