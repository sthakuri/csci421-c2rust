To resolve the issues related to modifying `Arc<Node>`, we need to avoid using `Arc` directly for mutable operations. Instead, we can use `Rc<RefCell<Node>>` which allows internal mutability through `RefCell`. Here is the corrected version of the `src/btree.rs` file:

### FILE: src/btree.rs
```rust
use std::cell::RefCell;
use std::rc::Rc;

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
    pub child_left: Option<Rc<RefCell<Node>>>,
    pub child_right: Option<Rc<RefCell<Node>>>,
}

pub struct BTree {
    pub node: Option<Rc<RefCell<Node>>>,
}

impl BTree {
    pub fn new_btree() -> Self {
        BTree { node: None }
    }

    pub fn add_entry(&mut self, key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) {
        let n_node = Node::new_node(key, key_len, value, value_len);
        if let Some(ref mut root) = self.node {
            root.borrow_mut().add_node(n_node);
        } else {
            self.node = Some(n_node);
        }
    }

    pub fn list_entries(&self) -> EntryList {
        let cap = self.get_entry_count();
        let mut list = EntryList {
            entries: Vec::with_capacity(cap),
            len: 0,
            cap,
        };
        if let Some(ref root) = self.node {
            root.borrow().list_node_entries(&mut list);
        }
        list
    }

    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut root) = self.node {
            let key_hash = calc_key_hash(key, key_len);
            self.node = Node::delete_node(root.clone(), key_hash, key.clone(), key_len);
        }
    }

    pub fn get_entry_count(&self) -> usize {
        if let Some(ref root) = self.node {
            root.borrow().get_node_count()
        } else {
            0
        }
    }

    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        if let Some(ref root) = self.node {
            let key_hash = calc_key_hash(key, key_len);
            root.borrow().find_value(key_hash, key.clone(), key_len)
        } else {
            None
        }
    }

    pub fn free_tree(&mut self) {
        // In Rust, dropping an Rc will automatically free the memory when the last reference is dropped.
        self.node.take();
    }
}

impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Rc<RefCell<Self>> {
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        let mut p_key = [0; BTREE_KEY_SIZE];
        p_key[..key_len].copy_from_slice(&key[..key_len]);
        let value = Value {
            value,
            len: value_len,
        };
        let key_hash = calc_key_hash(&key, key_len);
        Rc::new(RefCell::new(Node {
            key_hash,
            p_key,
            key_len,
            value,
            child_left: None,
            child_right: None,
        }))
    }

    pub fn add_node(&mut self, n_node: Rc<RefCell<Node>>) {
        if n_node.borrow().key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
                return;
            }
            if let Some(ref mut right) = self.child_right {
                right.borrow_mut().add_node(n_node);
            }
        } else if n_node.borrow().key_hash == self.key_hash {
            if self.p_key[..self.key_len] == n_node.borrow().p_key[..n_node.borrow().key_len] {
                self.value = n_node.borrow().value.clone();
                return;
            }
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
                return;
            }
            if let Some(ref mut left) = self.child_left {
                left.borrow_mut().add_node(n_node);
            }
        }
    }

    pub fn free_node(&mut self) {
        // No need to manually free memory in Rust, but we can clear the children.
        self.child_left.take();
        self.child_right.take();
    }

    pub fn delete_node(root: Rc<RefCell<Node>>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Rc<RefCell<Node>>> {
        let mut root = Rc::clone(&root);
        let key_len = min_size(BTREE_KEY_SIZE, key_len);
        let mut new_root = Some(Rc::clone(&root));

        if key_hash < root.borrow().key_hash {
            if let Some(ref mut left) = root.borrow_mut().child_left {
                root.borrow_mut().child_left = Node::delete_node(left.clone(), key_hash, key.clone(), key_len);
            }
        } else if key_hash > root.borrow().key_hash {
            if let Some(ref mut right) = root.borrow_mut().child_right {
                root.borrow_mut().child_right = Node::delete_node(right.clone(), key_hash, key.clone(), key_len);
            }
        } else {
            if root.borrow().p_key[..root.borrow().key_len] == key[..key_len] {
                if root.borrow().child_left.is_none() {
                    return root.borrow_mut().child_right.take();
                } else if root.borrow().child_right.is_none() {
                    return root.borrow_mut().child_left.take();
                }

                let mut temp = root.borrow().child_right.as_ref().unwrap().clone();
                while let Some(ref left) = temp.borrow().child_left {
                    temp = left.clone();
                }

                root.borrow_mut().key_hash = temp.borrow().key_hash;
                root.borrow_mut().p_key.copy_from_slice(&temp.borrow().p_key);
                root.borrow_mut().key_len = temp.borrow().key_len;
                root.borrow_mut().value = temp.borrow().value.clone();

                root.borrow_mut().child_right = Node::delete_node(root.borrow().child_right.take().unwrap(), temp.borrow().key_hash, temp.borrow().p_key.to_vec(), temp.borrow().key_len);
            }
        }

        new_root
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

        let key = BTreeKey {
            key: self.p_key[..self.key_len].to_vec(),
            len: self.key_len,
        };
        let value = self.value.clone();
        list.entries.push(Entry { key, value });
        list.len += 1;

        if let Some(ref right) = self.child_right {
            right.borrow().list_node_entries(list);
        }
    }

    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash {
            if self.p_key[..self.key_len] == key[..key_len] {
                return Some(self.value.clone());
            }
        }

        if key_hash > self.key_hash {
            if let Some(ref right) = self.child_right {
                return right.borrow().find_value(key_hash, key, key_len);
            }
        } else {
            if let Some(ref left) = self.child_left {
                return left.borrow().find_value(key_hash, key, key_len);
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
    let key_len = min_size(BTREE_KEY_SIZE, key_len);
    let mut key_sum: u32 = 0;
    for i in 0..key_len {
        key_sum %= u32::MAX;
        key_sum += (key[i] as u32 * (i as u32 + 1)) % u32::MAX;
    }
    key_sum
}

pub fn btree_malloc<T: Any>(_: usize) -> T {
    // This function is not needed in Rust as we use the heap allocator directly.
    unimplemented!()
}

pub fn btree_free<T: Any>(_: &T) {
    // Not needed in Rust, as memory management is handled by the allocator.
}
```

This solution uses `Rc<RefCell<Node>>` to allow shared ownership and interior mutability, which resolves the borrowing and assignment issues encountered with `Arc<Node>`.