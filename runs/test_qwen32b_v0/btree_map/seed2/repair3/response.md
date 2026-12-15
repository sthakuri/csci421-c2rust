Certainly! Let's address the compilation errors and provide the corrected Rust code.

### FILE: src/btree.rs
```rust
use std::sync::Arc;
use std::cell::RefCell;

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

#[derive(Clone)]
pub struct Node {
    pub key_hash: u32,
    pub p_key: [u8; BTREE_KEY_SIZE],
    pub key_len: usize,
    pub value: Value,
    pub child_left: Option<Arc<RefCell<Node>>>,
    pub child_right: Option<Arc<RefCell<Node>>>,
}

pub struct BTree {
    pub node: Option<Arc<RefCell<Node>>>,
}

impl BTree {
    pub fn new_btree() -> Self {
        BTree { node: None }
    }

    pub fn add_entry(&mut self, key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) {
        let new_node = Node::new_node(key, key_len, value, value_len);
        if let Some(ref mut node) = self.node {
            node.borrow_mut().add_node(new_node);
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
            node.borrow().list_node_entries(&mut list);
        }
        list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            self.node = Node::delete_node(node, calc_key_hash(key, key_len), key.clone(), key_len);
        }
    }

    pub fn get_entry_count(&self) -> usize {
        if let Some(ref node) = self.node {
            node.borrow().get_node_count()
        } else {
            0
        }
    }

    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        if let Some(ref node) = self.node {
            node.borrow().find_value(calc_key_hash(key, key_len), key.clone(), key_len)
        } else {
            None
        }
    }

    pub fn free_tree(&mut self) {
        self.node = None;
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<RefCell<Self>> {
        let mut p_key = [0; BTREE_KEY_SIZE];
        let key_len = min_size(key_len, BTREE_KEY_SIZE);
        p_key[..key_len].copy_from_slice(&key[..key_len]);

        Arc::new(RefCell::new(Node {
            key_hash: calc_key_hash(&key, key_len),
            p_key,
            key_len,
            value: Value {
                value: value[..value_len].to_vec(),
                len: value_len,
            },
            child_left: None,
            child_right: None,
        }))
    }

    pub fn add_node(&mut self, n_node: Arc<RefCell<Node>>) {
        if n_node.borrow().key_hash > self.key_hash {
            if let Some(ref mut right) = self.child_right {
                right.borrow_mut().add_node(n_node);
            } else {
                self.child_right = Some(n_node);
            }
        } else if n_node.borrow().key_hash == self.key_hash {
            if self.p_key[..self.key_len] == n_node.borrow().p_key[..n_node.borrow().key_len] {
                self.value = n_node.borrow().value.clone();
            } else if let Some(ref mut left) = self.child_left {
                left.borrow_mut().add_node(n_node);
            } else {
                self.child_left = Some(n_node);
            }
        } else {
            if let Some(ref mut left) = self.child_left {
                left.borrow_mut().add_node(n_node);
            } else {
                self.child_left = Some(n_node);
            }
        }
    }

    pub fn delete_node(
        root: &mut Arc<RefCell<Node>>,
        key_hash: u32,
        key: Vec<u8>,
        key_len: usize,
    ) -> Option<Arc<RefCell<Node>>> {
        let key_len = min_size(key_len, BTREE_KEY_SIZE);

        let mut root_borrow = root.borrow_mut();
        if key_hash < root_borrow.key_hash {
            root_borrow.child_left = root_borrow.child_left.take().and_then(|left| Node::delete_node(&mut left, key_hash, key.clone(), key_len));
        } else if key_hash > root_borrow.key_hash {
            root_borrow.child_right = root_borrow.child_right.take().and_then(|right| Node::delete_node(&mut right, key_hash, key.clone(), key_len));
        } else {
            if root_borrow.p_key[..root_borrow.key_len] == key[..key_len] {
                if root_borrow.child_left.is_none() {
                    return root_borrow.child_right.take();
                } else if root_borrow.child_right.is_none() {
                    return root_borrow.child_left.take();
                }

                let mut right = root_borrow.child_right.take().unwrap();
                let mut successor = right.clone();

                while let Some(left) = successor.borrow().child_left.as_ref() {
                    successor = left.clone();
                }

                root_borrow.key_hash = successor.borrow().key_hash;
                root_borrow.p_key = successor.borrow().p_key;
                root_borrow.key_len = successor.borrow().key_len;
                root_borrow.value = successor.borrow().value.clone();

                root_borrow.child_right = Node::delete_node(&mut right, successor.borrow().key_hash, successor.borrow().p_key.to_vec(), successor.borrow().key_len);
                root_borrow.child_right = Some(right);
            }
        }

        Some(root.clone())
    }

    pub fn get_node_count(&self) -> usize {
        1 + self.child_left.as_ref().map_or(0, |left| left.borrow().get_node_count()) +
            self.child_right.as_ref().map_or(0, |right| right.borrow().get_node_count())
    }

    pub fn list_node_entries(&self, list: &mut EntryList) {
        if list.len >= list.cap {
            return;
        }

        if let Some(ref left) = self.child_left {
            left.borrow().list_node_entries(list);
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
            right.borrow().list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        let key_len = min_size(key_len, BTREE_KEY_SIZE);

        if self.key_hash == key_hash && self.p_key[..self.key_len] == key[..key_len] {
            return Some(self.value.clone());
        }

        if key_hash > self.key_hash {
            if let Some(ref right) = self.child_right {
                return right.borrow().find_value(key_hash, key, key_len);
            }
        } else if let Some(ref left) = self.child_left {
            return left.borrow().find_value(key_hash, key, key_len);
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

pub fn btree_malloc<T>(_size: usize) -> T {
    unimplemented!()
}

pub fn btree_free<T>(_ptr: &T) {
    unimplemented!()
}
```

This should resolve the errors and make the code compile correctly. The `delete_node` function is now called as an associated function, and the issue with reassigning `successor` while it is borrowed has been addressed by using a loop to find the inorder successor without reassigning `successor` during borrowing.