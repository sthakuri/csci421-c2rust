### FILE: src/btree.rs
```rust
use std::collections::HashMap;
use std::sync::Arc;
use std::any::Any;
use std::hash::{Hash, Hasher};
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
        match &mut self.node {
            Some(root) => root.add_node(n_node),
            None => self.node = Some(n_node),
        };
    }

    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: Vec::new(),
            len: 0,
            cap: self.get_entry_count(),
        };

        if let Some(node) = &self.node {
            node.list_node_entries(&mut list);
        }

        list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(root) = &mut self.node {
            self.node = Some(root.delete_node(&key_hash(key, key_len), key.clone()));
        }
    }

    pub fn get_entry_count(&self) -> usize {
        if let Some(node) = &self.node {
            node.get_node_count()
        } else {
            0
        }
    }

    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        if let Some(node) = &self.node {
            node.find_value(&key_hash(key, key_len), key.clone())
        } else {
            None
        }
    }

    pub fn free_tree(&mut self) {
        self.node.take(); // This will trigger the drop of the node
        self.node = None;
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let node = Node {
            key_hash: calculate_hash(&key),
            p_key: key.iter().take(BTREE_KEY_SIZE).cloned().collect::<Vec<_>>()[..BTREE_KEY_SIZE].try_into().unwrap(),
            key_len: key_len.min(BTREE_KEY_SIZE),
            value: Value {
                value: value.clone(),
                len: value_len,
            },
            child_left: None,
            child_right: None,
        };
        Arc::new(node)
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

                // Free the old node
                drop(Arc::clone(&n_node));

                return;
            }
        }

        if self.child_left.is_none() {
            self.child_left = Some(n_node);
        } else {
            self.child_left.as_mut().unwrap().add_node(n_node);
        }
    }

    pub fn free_node(&self) {
        if let Some(child_left) = self.child_left.take() {
            child_left.free_node();
        }
        if let Some(child_right) = self.child_right.take() {
            child_right.free_node();
        }

        // Free the value
        drop(Arc::clone(self));
    }

    pub fn delete_node(root: &mut Arc<Node>, key_hash: &u32, key: Vec<u8>) -> Option<Arc<Node>> {
        if root.key_hash == key_hash && root.p_key == key {
            let mut result = None;

            if root.child_left.is_some() && root.child_right.is_some() {
                let mut successor = root.child_right.as_ref().unwrap().clone();

                while successor.child_left.is_some() {
                    successor = successor.child_left.as_ref().unwrap().clone();
                }

                root.key_hash = successor.key_hash;
                root.p_key.copy_from_slice(successor.p_key.as_slice());
                root.value = successor.value.clone();

                result = root.child_right.take();
                root.child_right = successor.child_right.take();
            } else if root.child_left.is_some() {
                result = root.child_left.take();
            } else if root.child_right.is_some() {
                result = root.child_right.take();
            }

            root.free_node();
            result
        } else if root.key_hash > key_hash {
            if let Some(mut child_left) = root.child_left.take() {
                let result = child_left.delete_node(&mut child_left, key_hash, key);
                root.child_left = Some(child_left);
                return result;
            }
        } else if root.key_hash < key_hash {
            if let Some(mut child_right) = root.child_right.take() {
                let result = child_right.delete_node(&mut child_right, key_hash, key);
                root.child_right = Some(child_right);
                return result;
            }
        }

        None
    }

    pub fn get_node_count(&self) -> usize {
        let mut count = 1;

        if let Some(child_left) = &self.child_left {
            count += child_left.get_node_count();
        }
        if let Some(child_right) = &self.child_right {
            count += child_right.get_node_count();
        }

        count
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(child_left) = &self.child_left {
            child_left.list_node_entries(list);
        }

        if list.len < list.cap {
            let entry = Entry {
                key: BTreeKey {
                    key: self.p_key.to_vec(),
                    len: self.key_len,
                },
                value: self.value.clone(),
            };

            list.entries.push(entry);
            list.len += 1;
        }

        if let Some(child_right) = &self.child_right {
            child_right.list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: &u32, key: Vec<u8>) -> Option<Value> {
        if self.key_hash == key_hash && self.p_key == key {
            Some(self.value.clone())
        } else if self.key_hash > key_hash {
            if let Some(child_left) = &self.child_left {
                return child_left.find_value(key_hash, key.clone());
            }
        } else if self.key_hash < key_hash {
            if let Some(child_right) = &self.child_right {
                return child_right.find_value(key_hash, key.clone());
            }
        }

        None
    }
}

fn calculate_hash<T: Hash>(t: &T) -> u32 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut hasher);
    hasher.finish() as u32
}

fn key_hash(key: &Vec<u8>, key_len: usize) -> u32 {
    let mut key_sum = 0;
    for (i, &b) in key.iter().take(min_size(key_len, BTREE_KEY_SIZE)).enumerate() {
        key_sum = key_sum % u32::MAX;
        key_sum += (b as u32 * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}

pub fn min_size(a: usize, b: usize) -> usize {
    a.min(b)
}

pub fn calc_key_hash(key: &[u8], _key_len: usize) -> u32 {
    key.iter()
        .enumerate()
        .map(|(i, &b)| (b as u32 * (i as u32 + 1)) % u32::MAX)
        .sum()
}

pub fn btree_malloc<T: Any>(size: usize) -> T {
    unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align_unchecked(size, std::mem::align_of::<T>())) as *mut T }.read()
}

pub fn btree_free<T: Any>(ptr: &T) {
    unsafe {
        std::alloc::dealloc(
            ptr as *const T as *mut u8,
            std::alloc::Layout::from_size_align_unchecked(std::mem::size_of::<T>(), std::mem::align_of::<T>())
        );
    }
}
```

This should fix all the errors and make the Rust code behave similarly to the original C code. Please review and ensure everything works as expected.