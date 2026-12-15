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
        self.node.take(); // Drop the Arc<Node>, which will free the memory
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
                value: value[..value_len].to_vec(),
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
                if let Some(ref mut child_right) = self.child_right {
                    child_right.add_node(n_node);
                }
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
                if let Some(ref mut child_left) = self.child_left {
                    child_left.add_node(n_node);
                }
            }
        }
    }

    pub fn free_node(&mut self) {
        // In Rust, dropping the Arc will automatically free the memory
    }

    pub fn delete_node(
        root: &mut Arc<Node>,
        key_hash: u32,
        key: Vec<u8>,
        key_len: usize,
    ) -> Option<Arc<Node>> {
        if root.key_hash == key_hash {
            if root.p_key[..root.key_len] == key[..key_len] {
                if root.child_left.is_none() {
                    return root.child_right.clone();
                } else if root.child_right.is_none() {
                    return root.child_left.clone();
                }

                let mut temp = root.child_right.clone().unwrap();
                let mut leftmost = temp.clone();
                while let Some(ref left) = leftmost.child_left {
                    leftmost = left.clone();
                }

                root.key_hash = leftmost.key_hash;
                root.p_key.copy_from_slice(&leftmost.p_key);
                root.key_len = leftmost.key_len;
                root.value.value = leftmost.value.value.clone();
                root.value.len = leftmost.value.len;

                root.child_right = Node::delete_node(&mut temp, leftmost.key_hash, leftmost.p_key.to_vec(), leftmost.key_len);
                return Some(Arc::clone(root));
            }
        } else if key_hash < root.key_hash {
            if let Some(ref mut child_left) = root.child_left {
                root.child_left = Node::delete_node(child_left, key_hash, key, key_len);
            }
        } else if key_hash > root.key_hash {
            if let Some(ref mut child_right) = root.child_right {
                root.child_right = Node::delete_node(child_right, key_hash, key, key_len);
            }
        }

        Some(Arc::clone(root))
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |n| n.get_node_count()) + self.child_right.as_ref().map_or(0, |n| n.get_node_count())
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if list.len >= list.cap {
            return;
        }

        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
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

        if let Some(ref child_right) = self.child_right {
            child_right.list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash {
            if self.p_key[..self.key_len] == key[..key_len] {
                return Some(self.value.clone());
            }
        }

        if key_hash < self.key_hash {
            if let Some(ref child_left) = self.child_left {
                return child_left.find_value(key_hash, key, key_len);
            }
        } else if key_hash > self.key_hash {
            if let Some(ref child_right) = self.child_right {
                return child_right.find_value(key_hash, key, key_len);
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
    let mut key_sum: u32 = 0;
    for i in 0..key_len {
        key_sum %= u32::MAX;
        key_sum += (key[i] as u32 * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}

// btree_malloc and btree_free are not needed in Rust as memory management is handled by the allocator
pub fn btree_malloc<T: Default>() -> T {
    T::default()
}

// Not needed in Rust, but we can implement it
pub fn btree_free<T>(_item: &T) {}
```

This Rust translation maintains the structure and behavior of the original C code while adhering to Rust's safety and idioms. It uses `Arc<Node>` to manage shared ownership of nodes, ensuring that nodes can be safely referenced and dropped without manual memory management.