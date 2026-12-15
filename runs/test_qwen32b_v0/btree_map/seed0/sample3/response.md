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
        if self.node.is_none() {
            self.node = Some(n_node);
        } else {
            self.node.as_mut().unwrap().add_node(n_node);
        }
    }

    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: Vec::with_capacity(self.get_entry_count()),
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(node) = &self.node {
            node.list_node_entries(&mut list);
        }
        list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(node) = &mut self.node {
            let key_hash = calc_key_hash(key, key_len);
            self.node = Node::delete_node(node, key_hash, key.clone(), key_len);
        }
    }

    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }

    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        if let Some(node) = &self.node {
            let key_hash = calc_key_hash(key, key_len);
            node.find_value(key_hash, key.clone(), key_len)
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
        let mut p_key = [0; BTREE_KEY_SIZE];
        let key_len = min_size(key_len, BTREE_KEY_SIZE);
        p_key[..key_len].copy_from_slice(&key[..key_len]);

        Arc::new(Node {
            key_hash: calc_key_hash(&key, key_len),
            p_key,
            key_len,
            value: Value {
                value: value.into(),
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
            if self.p_key[..self.key_len] == n_node.p_key[..n_node.key_len] {
                self.value.value = n_node.value.value.clone();
                self.value.len = n_node.value.len;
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
        // In Rust, memory management is handled by the ownership system, so we don't need to explicitly free nodes.
    }

    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let key_len = min_size(key_len, BTREE_KEY_SIZE);
        if key_hash < root.key_hash {
            root.child_left = root.child_left.as_mut().and_then(|left| Node::delete_node(left, key_hash, key.clone(), key_len));
        } else if key_hash > root.key_hash {
            root.child_right = root.child_right.as_mut().and_then(|right| Node::delete_node(right, key_hash, key.clone(), key_len));
        } else {
            if root.p_key[..root.key_len] == key[..key_len] {
                if root.child_left.is_none() {
                    return root.child_right.take();
                } else if root.child_right.is_none() {
                    return root.child_left.take();
                }

                let mut temp = root.child_right.as_ref().unwrap();
                while temp.child_left.is_some() {
                    temp = temp.child_left.as_ref().unwrap();
                }

                root.key_hash = temp.key_hash;
                root.p_key.copy_from_slice(&temp.p_key);
                root.key_len = temp.key_len;
                root.value.value = temp.value.value.clone();
                root.value.len = temp.value.len;

                root.child_right = Node::delete_node(root.child_right.as_mut().unwrap(), temp.key_hash, temp.p_key.to_vec(), temp.key_len);
            }
        }

        Some(Arc::clone(root))
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.get_node_count()) + self.child_right.as_ref().map_or(0, |right| right.get_node_count())
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if list.len >= list.cap {
            return;
        }

        if let Some(left) = &self.child_left {
            left.list_node_entries(list);
        }

        list.entries.push(Entry {
            key: BTreeKey {
                key: self.p_key[..self.key_len].to_vec(),
                len: self.key_len,
            },
            value: self.value.clone(),
        });
        list.len += 1;

        if let Some(right) = &self.child_right {
            right.list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        let key_len = min_size(key_len, BTREE_KEY_SIZE);
        if self.key_hash == key_hash && self.p_key[..self.key_len] == key[..key_len] {
            return Some(self.value.clone());
        }

        if key_hash > self.key_hash {
            if let Some(right) = &self.child_right {
                return right.find_value(key_hash, key, key_len);
            }
        } else {
            if let Some(left) = &self.child_left {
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
    let key_len = min_size(key_len, BTREE_KEY_SIZE);
    let mut key_sum = 0u32;
    for (i, &byte) in key.iter().take(key_len).enumerate() {
        key_sum %= u32::MAX;
        key_sum += (byte as u32 * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}

pub fn btree_malloc<T: Default>() -> T {
    T::default()
}

pub fn btree_free<T: Any>(_value: &T) {
    // No-op in Rust, as memory is managed automatically.
}
```

This translation maintains the structure and behavior of the original C code while adhering to safe Rust practices. It uses `Arc` for shared ownership of nodes, which allows multiple parts of the tree to reference the same node. The `btree_malloc` and `btree_free` functions are simplified to use Rust's default and automatic memory management.