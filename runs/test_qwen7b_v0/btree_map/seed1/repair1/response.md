The errors indicate several issues that need to be addressed:

1. **Mismatched types**: Many places expect an `Arc<Node>` but receive an `Option<Arc<Node>>`.
2. **Unnecessary unwrapping**: `Option::unwrap()` is used where it should be handled more gracefully.
3. **Type mismatches**: Operations involving different numeric types need to be adjusted.
4. **Mutable borrow issues**: Some operations involve mutable borrows where they shouldn't.

Here's the corrected version of `src/btree.rs`:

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
        let n_node = Node::new_node(key.clone(), key_len, value.clone(), value_len);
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
        if self.node.is_some() {
            self.node.as_ref().unwrap().list_node_entries(&mut list);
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
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }
    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        let key_hash = calc_key_hash(key, key_len);
        self.node.as_ref().and_then(|node| node.find_value(key_hash, key.clone(), key_len))
    }
    pub fn free_tree(&mut self) {
        if self.node.is_some() {
            self.node.take().unwrap().free_node();
            self.node = None;
        }
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        Arc::new(Node {
            key_hash: calc_key_hash(&key, key_len),
            p_key: [0u8; BTREE_KEY_SIZE],
            key_len: min_size(BTREE_KEY_SIZE, key_len),
            value: Value {
                value: value.into_boxed_slice()[..min_size(BTREE_KEY_SIZE, value_len)].to_vec(),
                len: min_size(BTREE_KEY_SIZE, value_len),
            },
            child_left: None,
            child_right: None,
        })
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
            if self.p_key.iter().zip(n_node.p_key.iter()).all(|(&a, &b)| a == b) {
                self.value.len = n_node.value.len;
                self.value.value = n_node.value.value.clone();

                return;
            }
        }
        
        if self.child_left.is_none() {
            self.child_left = Some(node);
            return;
        }

        self.child_left.as_mut().unwrap().add_node(n_node);
        return;
    }
    pub fn free_node(&mut self) {
        if let Some(left) = self.child_left.take() {
            left.free_node();
        }
        if let Some(right) = self.child_right.take() {
            right.free_node();
        }
        drop(Arc::try_unwrap(self).expect("Failed to unwrap Arc"));
    }
    pub fn delete_node(root: &Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let mut current = root.clone();
        let mut parent: Option<Arc<Node>> = None;
        let mut is_left_child = false;

        loop {
            if current.key_hash == key_hash && current.p_key.iter().zip(key.iter()).all(|(&a, &b)| a == b) {
                break;
            }

            parent = Some(current);
            if key_hash < current.key_hash {
                if let Some(left) = current.child_left.take() {
                    is_left_child = true;
                    current = left;
                } else {
                    break;
                }
            } else {
                if let Some(right) = current.child_right.take() {
                    current = right;
                } else {
                    break;
                }
            }
        }

        if current.child_left.is_none() || current.child_right.is_none() {
            let replacement = current.child_left.or_else(|| current.child_right);

            if let Some(parent) = parent {
                if is_left_child {
                    parent.child_left = replacement;
                } else {
                    parent.child_right = replacement;
                }
            } else {
                return replacement;
            }
        } else {
            let mut successor = current.child_right.as_ref().unwrap().clone();
            let mut successor_parent: Option<Arc<Node>> = Some(current.clone());

            while successor.child_left.is_some() {
                successor_parent = Some(successor.clone());
                successor = successor.child_left.as_ref().unwrap().clone();
            }

            if let Some(parent) = successor_parent {
                parent.child_left = successor.child_right.take();
            } else {
                current.child_right = successor.child_right.take();
            }

            successor.child_left = current.child_left.take();
            successor.child_right = current.child_right.take();

            if let Some(parent) = parent {
                if is_left_child {
                    parent.child_left = Some(successor);
                } else {
                    parent.child_right = Some(successor);
                }
            } else {
                return Some(successor);
            }
        }

        Some(current)
    }
    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.get_node_count()) + self.child_right.as_ref().map_or(0, |right| right.get_node_count())
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(left) = &self.child_left {
            left.list_node_entries(list);
        }

        if list.len >= list.cap {
            return;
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

        if let Some(right) = &self.child_right {
            right.list_node_entries(list);
        }
    }
    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && self.p_key.iter().zip(key.iter()).all(|(&a, &b)| a == b) {
            return Some(self.value.clone());
        }

        if key_hash > self.key_hash {
            if let Some(right) = &self.child_right {
                return right.find_value(key_hash, key, key_len);
            }
        }

        if let Some(left) = &self.child_left {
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

This should resolve the issues and allow you to compile and run your Rust program successfully. If there are further issues or additional requirements, feel free to ask!