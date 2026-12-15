### FILE: src/btree.rs
```rust
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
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
        let n_node = Node::new_node(key.clone(), key_len, value.clone(), value_len);
        if self.node.is_none() {
            self.node = Some(n_node);
            return;
        }
        
        self.node.as_mut().unwrap().write().unwrap().add_node(n_node);
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: Vec::new(),
            len: 0,
            cap: self.get_entry_count(),
        };
        if self.node.is_some() {
            self.node.as_ref().unwrap().read().unwrap().list_node_entries(&mut list);
        }
        list
    }
    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if self.node.is_some() {
            let key_hash = calc_key_hash(key, key_len);
            let new_root = Node::delete_node(&self.node.as_ref().unwrap(), key_hash, key.clone(), key_len);
            self.node = Some(new_root.unwrap());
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
        if self.node.is_some() {
            self.node.take().unwrap().write().unwrap().free_node();
            self.node = None;
        }
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(Node {
            key_hash: calc_key_hash(&key, key_len),
            p_key: [0u8; BTREE_KEY_SIZE],
            key_len: min_size(BTREE_KEY_SIZE, key_len),
            value: Value {
                value: value.into_boxed_slice()[..min_size(BTREE_KEY_SIZE, value_len)].to_vec(),
                len: min_size(BTREE_KEY_SIZE, value_len),
            },
            child_left: None,
            child_right: None,
        }))
    }
    pub fn add_node(&mut self, n_node: Arc<RwLock<Node>>) {
        if n_node.read().unwrap().key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
                return;
            }
            
            self.child_right.as_mut().unwrap().write().unwrap().add_node(n_node);
            return;
        }

        if n_node.read().unwrap().key_hash == self.key_hash {
            if self.p_key.iter().zip(n_node.read().unwrap().p_key.iter()).all(|(&a, &b)| a == b) {
                self.value.len = n_node.read().unwrap().value.len;
                self.value.value = n_node.read().unwrap().value.value.clone();

                return;
            }
        }
        
        if self.child_left.is_none() {
            self.child_left = Some(n_node);
            return;
        }

        self.child_left.as_mut().unwrap().write().unwrap().add_node(n_node);
        return;
    }
    pub fn free_node(&mut self) {
        if let Some(left) = self.child_left.take() {
            left.write().unwrap().free_node();
        }
        if let Some(right) = self.child_right.take() {
            right.write().unwrap().free_node();
        }
        drop(Arc::try_unwrap(self).expect("Failed to unwrap Arc"));
    }
    pub fn delete_node(root: &Arc<RwLock<Node>>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<RwLock<Node>>> {
        let mut current = root.clone();
        let mut parent: Option<Arc<RwLock<Node>>> = None;
        let mut is_left_child = false;

        loop {
            if current.read().unwrap().key_hash == key_hash && current.read().unwrap().p_key.iter().zip(key.iter()).all(|(&a, &b)| a == b) {
                break;
            }

            parent = Some(current.clone());
            if key_hash < current.read().unwrap().key_hash {
                if let Some(left) = current.read().unwrap().child_left.clone() {
                    is_left_child = true;
                    current = left;
                } else {
                    break;
                }
            } else {
                if let Some(right) = current.read().unwrap().child_right.clone() {
                    current = right;
                } else {
                    break;
                }
            }
        }

        if current.read().unwrap().child_left.is_none() || current.read().unwrap().child_right.is_none() {
            let replacement = current.read().unwrap().child_left.or_else(|| current.read().unwrap().child_right);

            if let Some(parent) = parent {
                if is_left_child {
                    parent.write().unwrap().child_left = replacement;
                } else {
                    parent.write().unwrap().child_right = replacement;
                }
            } else {
                return replacement;
            }
        } else {
            let mut successor = current.read().unwrap().child_right.as_ref().unwrap().clone();
            let mut successor_parent: Option<Arc<RwLock<Node>>> = Some(current.clone());

            while successor.read().unwrap().child_left.is_some() {
                successor_parent = Some(successor.clone());
                successor = successor.read().unwrap().child_left.as_ref().unwrap().clone();
            }

            if let Some(parent) = successor_parent {
                parent.write().unwrap().child_left = successor.read().unwrap().child_right.take();
            } else {
                current.write().unwrap().child_right = successor.read().unwrap().child_right.take();
            }

            successor.write().unwrap().child_left = current.read().unwrap().child_left.take();
            successor.write().unwrap().child_right = current.read().unwrap().child_right.take();

            if let Some(parent) = parent {
                if is_left_child {
                    parent.write().unwrap().child_left = Some(successor);
                } else {
                    parent.write().unwrap().child_right = Some(successor);
                }
            } else {
                return Some(successor);
            }
        }

        Some(current)
    }
    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.read().unwrap().get_node_count()) + self.child_right.as_ref().map_or(0, |right| right.read().unwrap().get_node_count())
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(left) = &self.child_left {
            left.read().unwrap().list_node_entries(list);
        }

        if list.len >= list.cap {
            return;
        }

        let entry = Entry {
            key: BTreeKey {
                key: self.read().unwrap().p_key.to_vec(),
                len: self.read().unwrap().key_len,
            },
            value: self.read().unwrap().value.clone(),
        };

        list.entries.push(entry);
        list.len += 1;

        if let Some(right) = &self.child_right {
            right.read().unwrap().list_node_entries(list);
        }
    }
    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.read().unwrap().key_hash == key_hash && self.read().unwrap().p_key.iter().zip(key.iter()).all(|(&a, &b)| a == b) {
            return Some(self.read().unwrap().value.clone());
        }

        if key_hash > self.read().unwrap().key_hash {
            if let Some(right) = &self.child_right {
                return right.read().unwrap().find_value(key_hash, key, key_len);
            }
        }

        if let Some(left) = &self.child_left {
            return left.read().unwrap().find_value(key_hash, key, key_len);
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
    let byte_key: &[u8] = &key[0..min_size(BTREE_KEY_SIZE, key_len)];
    for i in 0..byte_key.len() {
        key_sum += (byte_key[i] as u32 * ((i + 1) as u32)) % u32::MAX;
    }

    key_sum % u32::MAX
}
pub fn btree_malloc<T: Any>(size: usize) -> T {
    unsafe {
        let ptr = std::alloc::alloc(std::alloc::Layout::from_size_align_unchecked(size, std::mem::align_of::<T>()));
        std::ptr::write(ptr.cast::<T>(), std::mem::zeroed());
        *(std::ptr::addr_of_mut!(*(ptr.cast::<T>())) as *mut T)
    }
}
// Not needed in Rust, but we can implement it
pub fn btree_free<T: Any>(_ptr: &T) {
    // No-op in Rust
}
```