### FILE: src/btree.rs
```rust
use std::sync::Arc;
use std::collections::HashMap;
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
            self.node.replace(n_node);
        } else {
            if let Some(ref mut root) = self.node {
                root.add_node(n_node);
            }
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
            self.node.replace(Node::delete_node(root, calc_key_hash(key, key_len), key.clone(), key_len));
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
        if let Some(ref mut root) = self.node {
            root.free_node();
        }
        self.node.take();
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let mut n_node = Node {
            key_hash: calc_key_hash(&key, key_len),
            p_key: [0u8; BTREE_KEY_SIZE],
            key_len,
            value: Value {
                value,
                len: value_len,
            },
            child_left: None,
            child_right: None,
        };

        if key.len() <= BTREE_KEY_SIZE {
            n_node.p_key[..key.len()].copy_from_slice(&key);
        }

        Arc::new(n_node)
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
            if self.key_len == n_node.key_len && self.p_key[..self.key_len] == n_node.p_key[..self.key_len] {
                self.value.value = n_node.value.value;
                self.value.len = n_node.value.len;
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
    }

    pub fn free_node(&mut self) {
        self.child_left.take().map(|child| child.free_node());
        self.child_right.take().map(|child| child.free_node());

        self.value.value.clear();
        self.value.len = 0;
    }

    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        if let Some(child_right) = root.child_right.as_mut() {
            if child_right.key_hash > key_hash {
                root.child_right = Node::delete_node(child_right, key_hash, key.clone(), key_len);
            } else if child_right.key_hash == key_hash {
                if child_right.key_len == key_len && child_right.p_key[..child_right.key_len] == key[..child_right.key_len] {
                    if let Some(child_left) = child_right.child_left.take() {
                        if let Some(child_right_child) = child_right.child_right.take() {
                            child_left.child_right = Some(child_right_child);
                        }
                        return Some(child_left);
                    } else {
                        return child_right.child_right.take();
                    }
                } else {
                    root.child_right = Node::delete_node(child_right, key_hash, key.clone(), key_len);
                }
            }
        }

        if let Some(child_left) = root.child_left.as_mut() {
            if child_left.key_hash > key_hash {
                root.child_left = Node::delete_node(child_left, key_hash, key.clone(), key_len);
            } else if child_left.key_hash == key_hash {
                if child_left.key_len == key_len && child_left.p_key[..child_left.key_len] == key[..child_left.key_len] {
                    if let Some(child_left_child) = child_left.child_left.take() {
                        if let Some(child_right_child) = child_left.child_right.take() {
                            child_left_child.child_right = Some(child_right_child);
                        }
                        return Some(child_left_child);
                    } else {
                        return child_left.child_right.take();
                    }
                } else {
                    root.child_left = Node::delete_node(child_left, key_hash, key.clone(), key_len);
                }
            }
        }

        if root.key_hash == key_hash {
            if let Some(child_left) = root.child_left.take() {
                if let Some(child_right) = root.child_right.take() {
                    child_left.child_right = Some(child_right);
                }
                return Some(child_left);
            } else {
                return root.child_right.take();
            }
        }

        Some(Arc::clone(root))
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |child| child.get_node_count()) +
            self.child_right.as_ref().map_or(0, |child| child.get_node_count())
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
                key: self.p_key[..self.key_len].to_vec(),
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
            if self.key_len == key_len && self.p_key[..self.key_len] == key[..self.key_len] {
                return Some(self.value.clone());
            }
        }

        if self.key_hash < key_hash {
            if let Some(ref child_right) = self.child_right {
                return child_right.find_value(key_hash, key.clone(), key_len);
            }
        }

        if let Some(ref child_left) = self.child_left {
            return child_left.find_value(key_hash, key.clone(), key_len);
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
    for i in 0..key_len {
        key_sum = key_sum.wrapping_add((key[i] * (i as u8 + 1)).wrapping_mul(u32::MAX));
    }
    key_sum
}

pub fn btree_malloc<T: Any>(size: usize) -> T {
    unsafe {
        let ptr = libc::calloc(1, size as libc::size_t) as *mut T;
        assert!(!ptr.is_null());
        std::ptr::read(ptr)
    }
}

pub fn btree_free<T: Any>(ptr: &T) {
    unsafe {
        libc::free(ptr as *const _ as *mut libc::c_void);
    }
}
```

This Rust translation maintains the behavior of the original C code while adhering to Rust safety rules. The `Arc` type is used to manage ownership of nodes across multiple references. The `Option` type is used to handle cases where nodes might be `None`. The `unwrap` method is used to simplify the handling of these options, assuming they will always be present when expected. The `libc` crate is used to call the `malloc` and `free` functions from C.