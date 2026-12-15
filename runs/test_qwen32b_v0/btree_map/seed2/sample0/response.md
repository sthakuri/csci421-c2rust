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
        if let Some(ref mut node) = self.node {
            node.add_node(new_node);
        } else {
            self.node = Some(new_node);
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
            self.node = node.delete_node(calc_key_hash(key, key_len), key.clone(), key_len);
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
        self.node = None;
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
            if let Some(ref mut right) = self.child_right {
                right.add_node(n_node);
            } else {
                self.child_right = Some(n_node);
            }
        } else if n_node.key_hash == self.key_hash {
            if self.p_key[..self.key_len] == n_node.p_key[..n_node.key_len] {
                self.value = n_node.value.clone();
            } else if let Some(ref mut left) = self.child_left {
                left.add_node(n_node);
            } else {
                self.child_left = Some(n_node);
            }
        } else {
            if let Some(ref mut left) = self.child_left {
                left.add_node(n_node);
            } else {
                self.child_left = Some(n_node);
            }
        }
    }

    pub fn delete_node(
        root: &mut Arc<Node>,
        key_hash: u32,
        key: Vec<u8>,
        key_len: usize,
    ) -> Option<Arc<Node>> {
        if root.is_none() {
            return None;
        }

        let key_len = min_size(key_len, BTREE_KEY_SIZE);

        let mut root = Arc::make_mut(root);
        if key_hash < root.key_hash {
            root.child_left = Node::delete_node(&mut root.child_left, key_hash, key.clone(), key_len);
        } else if key_hash > root.key_hash {
            root.child_right = Node::delete_node(&mut root.child_right, key_hash, key.clone(), key_len);
        } else {
            if root.p_key[..root.key_len] == key[..key_len] {
                if root.child_left.is_none() {
                    return root.child_right.take();
                } else if root.child_right.is_none() {
                    return root.child_left.take();
                }

                let mut right = root.child_right.take().unwrap();
                let mut successor = right.clone();

                while successor.child_left.is_some() {
                    successor = successor.child_left.as_ref().unwrap().clone();
                }

                root.key_hash = successor.key_hash;
                root.p_key = successor.p_key;
                root.key_len = successor.key_len;
                root.value = successor.value.clone();

                root.child_right = Node::delete_node(&mut right, successor.key_hash, successor.p_key.to_vec(), successor.key_len);
                root.child_right = Some(right);
            }
        }

        Some(Arc::from(root))
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.get_node_count()) +
            self.child_right.as_ref().map_or(0, |right| right.get_node_count())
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
        let key_len = min_size(key_len, BTREE_KEY_SIZE);

        if self.key_hash == key_hash && self.p_key[..self.key_len] == key[..key_len] {
            return Some(self.value.clone());
        }

        if key_hash > self.key_hash {
            if let Some(ref right) = self.child_right {
                return right.find_value(key_hash, key, key_len);
            }
        } else if let Some(ref left) = self.child_left {
            return left.find_value(key_hash, key, key_len);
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
    let key_len = min_size(key_len, BTREE_KEY_SIZE);

    for i in 0..key_len {
        key_sum = key_sum % u32::MAX;
        key_sum += (key[i] as u32 * (i as u32 + 1)) % u32::MAX;
    }

    key_sum
}

pub fn btree_malloc<T: Any>(_size: usize) -> T {
    unimplemented!()
}

pub fn btree_free<T: Any>(_ptr: &T) {
    unimplemented!()
}
```

This Rust implementation mirrors the behavior of the original C code while adhering to Rust's safety and idioms. It uses `Arc<Node>` to handle shared ownership of nodes, which allows nodes to be safely added and removed from the tree without running into issues with borrowing and lifetimes. The `EntryList` is used to store the entries in the tree when listing them.