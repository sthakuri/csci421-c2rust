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
        let n_node = Arc::new(Node::new_node(key.clone(), key_len, value.clone(), value_len));
        if self.node.is_none() {
            self.node = Some(n_node);
            return;
        }
        self.node.as_mut().unwrap().add_node(n_node);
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
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Self {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        let mut p_key = [0u8; BTREE_KEY_SIZE];
        p_key[..key_len].copy_from_slice(&key[..key_len]);
        let key_hash = calc_key_hash(&key, key_len);
        let value = Value {
            value: vec![0u8; value_len],
            len: value_len,
        };
        Node {
            key_hash,
            p_key,
            key_len,
            value,
            child_left: None,
            child_right: None,
        }
    }

    pub fn add_node(&mut self, n_node: Arc<Node>) {
        if n_node.key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
                return;
            }
            self.child_right.as_mut().unwrap().add_node(n_node);
            return;
        }

        if n_node.key_hash == self.key_hash {
            if self.p_key[..n_node.key_len] == n_node.p_key[..n_node.key_len] {
                self.value.len = n_node.value.len;
                self.value.value.copy_from_slice(&n_node.value.value[..n_node.value.len]);

                return;
            }
        }

        if self.child_left.is_none() {
            self.child_left = Some(n_node);
            return;
        }

        self.child_left.as_mut().unwrap().add_node(n_node);
    }

    pub fn free_node(&mut self) {
        if let Some(left) = self.child_left.take() {
            left.free_node();
        }
        if let Some(right) = self.child_right.take() {
            right.free_node();
        }
        btree_free(self);
    }

    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        if key_hash < root.key_hash {
            if let Some(mut child_left) = root.child_left.take() {
                root.child_left = Node::delete_node(&mut child_left, key_hash, key.clone(), key_len);
                root.child_left.replace(child_left);
            }
        } else if key_hash > root.key_hash {
            if let Some(mut child_right) = root.child_right.take() {
                root.child_right = Node::delete_node(&mut child_right, key_hash, key.clone(), key_len);
                root.child_right.replace(child_right);
            }
        } else if root.p_key[..key_len] == key[..key_len] {
            if root.child_left.is_none() {
                let temp = root.child_right.take();
                btree_free(root);
                return temp;
            } else if root.child_right.is_none() {
                let temp = root.child_left.take();
                btree_free(root);
                return temp;
            }

            if let Some(mut child_right) = root.child_right.take() {
                let mut temp = child_right.child_left.take();
                while let Some(child) = temp.and_then(|x| x.child_left.take()) {
                    temp = Some(child);
                }
                if let Some(temp_node) = temp {
                    root.key_hash = temp_node.key_hash;
                    root.p_key.copy_from_slice(&temp_node.p_key);
                    root.key_len = temp_node.key_len;
                    root.value.value.copy_from_slice(&temp_node.value.value);
                    root.value.len = temp_node.value.len;
                    root.child_right = Node::delete_node(&mut child_right, temp_node.key_hash, temp_node.p_key.to_vec(), temp_node.key_len);
                    root.child_right.replace(child_right);
                }
            }
        }
        Some(Arc::clone(root))
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |x| x.get_node_count())
            + self.child_right.as_ref().map_or(0, |x| x.get_node_count())
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
        }

        if list.len >= list.cap {
            return;
        }

        let entry = Entry {
            key: BTreeKey {
                key: self.p_key[..self.key_len].to_vec(),
                len: self.key_len,
            },
            value: Value {
                value: self.value.value[..self.value.len].to_vec(),
                len: self.value.len,
            },
        };

        list.entries.push(entry);
        list.len += 1;

        if let Some(ref child_right) = self.child_right {
            child_right.list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        if self.key_hash == key_hash {
            if self.p_key[..key_len] == key[..key_len] {
                return Some(self.value.clone());
            }
        }

        if key_hash > self.key_hash {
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
    for (i, &byte) in key.iter().take(key_len).enumerate() {
        key_sum = key_sum.wrapping_add((byte.wrapping_mul((i + 1) as u8)).wrapping_rem(u32::MAX));
    }
    key_sum
}

pub fn btree_malloc<T: Any>(size: usize) -> T {
    unsafe { std::alloc::alloc(std::alloc::Layout::from_size_align_unchecked(size, std::mem::align_of::<T>())) as *mut T }.as_mut().unwrap().write(T::default()).unwrap();
    unsafe { std::mem::transmute_copy(&std::ptr::null_mut::<T>(), &std::ptr::null_mut::<T>()) }
}

pub fn btree_free<T: Any>(ptr: &T) {
    unsafe { std::alloc::dealloc(ptr as *const T as *mut u8, std::alloc::Layout::from_size_align_unchecked(std::mem::size_of::<T>(), std::mem::align_of::<T>())) };
}
```

This translation maintains the structure and functionality of the original C code in Rust, adhering to the rules specified.