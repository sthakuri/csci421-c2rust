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
        } else {
            self.node.as_mut().unwrap().add_node(n_node);
        }
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: vec![],
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(node) = &self.node {
            node.list_node_entries(&mut list);
        }
        list
    }
    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            self.node = Node::delete_node(&mut node, calc_key_hash(key, key_len), key.clone(), key_len);
        }
    }
    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }
    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        self.node.as_ref().and_then(|node| node.find_value(calc_key_hash(key, key_len), key.clone(), key_len))
    }
    pub fn free_tree(&mut self) {
        if let Some(node) = self.node.take() {
            node.free_node();
        }
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let mut node = Node {
            key_hash: 0,
            p_key: [0; BTREE_KEY_SIZE],
            key_len: 0,
            value: Value {
                value: vec![],
                len: 0,
            },
            child_left: None,
            child_right: None,
        };
        if key.len() <= BTREE_KEY_SIZE {
            node.p_key[..key.len()].copy_from_slice(&key);
        } else {
            node.p_key.copy_from_slice(&key[..BTREE_KEY_SIZE]);
        }
        node.key_hash = calc_key_hash(&key, key_len);
        node.key_len = key_len.min(BTREE_KEY_SIZE);
        node.value.value = value;
        node.value.len = value_len;
        Arc::new(node)
    }
    pub fn add_node(&mut self, n_node: Arc<Node>) {
        if n_node.key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
            } else {
                self.child_right.as_mut().unwrap().add_node(n_node);
            }
        } else if n_node.key_hash == self.key_hash && self.key_len == n_node.key_len && self.p_key[..self.key_len] == n_node.p_key[..self.key_len] {
            self.value = n_node.value.clone();
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
            } else {
                self.child_left.as_mut().unwrap().add_node(n_node);
            }
        }
    }
    pub fn free_node(&mut self) {
        if let Some(child_left) = self.child_left.take() {
            child_left.free_node();
        }
        if let Some(child_right) = self.child_right.take() {
            child_right.free_node();
        }
        self.value.value.clear();
    }
    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let mut current = root.clone();
        loop {
            match current.key_hash.cmp(&key_hash) {
                std::cmp::Ordering::Less => {
                    if let Some(ref mut child_right) = current.child_right {
                        current = child_right.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Greater => {
                    if let Some(ref mut child_left) = current.child_left {
                        current = child_left.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Equal => {
                    if current.key_len == key_len && current.p_key[..current.key_len] == key[..current.key_len] {
                        if current.child_left.is_none() {
                            let right_child = current.child_right.take();
                            return right_child;
                        } else if current.child_right.is_none() {
                            let left_child = current.child_left.take();
                            return left_child;
                        } else {
                            if let Some(mut successor) = Node::find_successor(&mut current.child_right.unwrap()).take() {
                                successor.child_left = current.child_left.take();
                                successor.child_right = current.child_right.take();
                                return Some(successor);
                            }
                        }
                    } else {
                        break;
                    }
                }
            }
        }
        Some(current)
    }
    pub fn get_node_count(&self) -> usize {
        let mut count = 1;
        if let Some(ref child_left) = self.child_left {
            count += child_left.get_node_count();
        }
        if let Some(ref child_right) = self.child_right {
            count += child_right.get_node_count();
        }
        count
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
        }
        if list.len < list.cap {
            list.entries.push(Entry {
                key: BTreeKey {
                    key: self.p_key[..self.key_len].to_vec(),
                    len: self.key_len,
                },
                value: self.value.clone(),
            });
            list.len += 1;
        }
        if let Some(ref child_right) = self.child_right {
            child_right.list_node_entries(list);
        }
    }
    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && self.key_len == key_len && self.p_key[..self.key_len] == key[..self.key_len] {
            Some(self.value.clone())
        } else if key_hash > self.key_hash {
            self.child_right.as_ref().and_then(|child_right| child_right.find_value(key_hash, key, key_len))
        } else {
            self.child_left.as_ref().and_then(|child_left| child_left.find_value(key_hash, key, key_len))
        }
    }
    fn find_successor(node: &mut Arc<Node>) -> Option<Arc<Node>> {
        let mut current = node.clone();
        while let Some(ref child_left) = current.child_left {
            current = child_left.clone();
        }
        Some(current)
    }
}
pub fn min_size(a: usize, b: usize) -> usize {
    a.min(b)
}
pub fn calc_key_hash(key: &Vec<u8>, key_len: usize) -> u32 {
    let mut key_sum = 0;
    for (i, byte) in key.iter().enumerate() {
        key_sum = (key_sum % u32::MAX + (u32::from(*byte) * (i as u32 + 1)) % u32::MAX) % u32::MAX;
    }
    key_sum
}
pub fn btree_malloc<T: Any>(size: usize) -> T {
    let ptr = Box::into_raw(vec![0; size]).into_boxed_slice();
    let ptr = ptr.as_mut_ptr() as *mut T;
    unsafe { Box::from_raw(ptr) }
}
pub fn btree_free<T: Any>(_ptr: &T) {
    // In Rust, memory management is handled automatically
}
```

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
        } else {
            self.node.as_mut().unwrap().add_node(n_node);
        }
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: vec![],
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(node) = &self.node {
            node.list_node_entries(&mut list);
        }
        list
    }
    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            self.node = Node::delete_node(&mut node, calc_key_hash(key, key_len), key.clone(), key_len);
        }
    }
    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }
    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        self.node.as_ref().and_then(|node| node.find_value(calc_key_hash(key, key_len), key.clone(), key_len))
    }
    pub fn free_tree(&mut self) {
        if let Some(node) = self.node.take() {
            node.free_node();
        }
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let mut node = Node {
            key_hash: 0,
            p_key: [0; BTREE_KEY_SIZE],
            key_len: 0,
            value: Value {
                value: vec![],
                len: 0,
            },
            child_left: None,
            child_right: None,
        };
        if key.len() <= BTREE_KEY_SIZE {
            node.p_key[..key.len()].copy_from_slice(&key);
        } else {
            node.p_key.copy_from_slice(&key[..BTREE_KEY_SIZE]);
        }
        node.key_hash = calc_key_hash(&key, key_len);
        node.key_len = key_len.min(BTREE_KEY_SIZE);
        node.value.value = value;
        node.value.len = value_len;
        Arc::new(node)
    }
    pub fn add_node(&mut self, n_node: Arc<Node>) {
        if n_node.key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
            } else {
                self.child_right.as_mut().unwrap().add_node(n_node);
            }
        } else if n_node.key_hash == self.key_hash && self.key_len == n_node.key_len && self.p_key[..self.key_len] == n_node.p_key[..self.key_len] {
            self.value = n_node.value.clone();
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
            } else {
                self.child_left.as_mut().unwrap().add_node(n_node);
            }
        }
    }
    pub fn free_node(&mut self) {
        if let Some(child_left) = self.child_left.take() {
            child_left.free_node();
        }
        if let Some(child_right) = self.child_right.take() {
            child_right.free_node();
        }
        self.value.value.clear();
    }
    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let mut current = root.clone();
        loop {
            match current.key_hash.cmp(&key_hash) {
                std::cmp::Ordering::Less => {
                    if let Some(ref mut child_right) = current.child_right {
                        current = child_right.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Greater => {
                    if let Some(ref mut child_left) = current.child_left {
                        current = child_left.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Equal => {
                    if current.key_len == key_len && current.p_key[..current.key_len] == key[..current.key_len] {
                        if current.child_left.is_none() {
                            let right_child = current.child_right.take();
                            return right_child;
                        } else if current.child_right.is_none() {
                            let left_child = current.child_left.take();
                            return left_child;
                        } else {
                            if let Some(mut successor) = Node::find_successor(&mut current.child_right.unwrap()).take() {
                                successor.child_left = current.child_left.take();
                                successor.child_right = current.child_right.take();
                                return Some(successor);
                            }
                        }
                    } else {
                        break;
                    }
                }
            }
        }
        Some(current)
    }
    pub fn get_node_count(&self) -> usize {
        let mut count = 1;
        if let Some(ref child_left) = self.child_left {
            count += child_left.get_node_count();
        }
        if let Some(ref child_right) = self.child_right {
            count += child_right.get_node_count();
        }
        count
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
        }
        if list.len < list.cap {
            list.entries.push(Entry {
                key: BTreeKey {
                    key: self.p_key[..self.key_len].to_vec(),
                    len: self.key_len,
                },
                value: self.value.clone(),
            });
            list.len += 1;
        }
        if let Some(ref child_right) = self.child_right {
            child_right.list_node_entries(list);
        }
    }
    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && self.key_len == key_len && self.p_key[..self.key_len] == key[..self.key_len] {
            Some(self.value.clone())
        } else if key_hash > self.key_hash {
            self.child_right.as_ref().and_then(|child_right| child_right.find_value(key_hash, key, key_len))
        } else {
            self.child_left.as_ref().and_then(|child_left| child_left.find_value(key_hash, key, key_len))
        }
    }
    fn find_successor(node: &mut Arc<Node>) -> Option<Arc<Node>> {
        let mut current = node.clone();
        while let Some(ref child_left) = current.child_left {
            current = child_left.clone();
        }
        Some(current)
    }
}
pub fn min_size(a: usize, b: usize) -> usize {
    a.min(b)
}
pub fn calc_key_hash(key: &Vec<u8>, key_len: usize) -> u32 {
    let mut key_sum = 0;
    for (i, byte) in key.iter().enumerate() {
        key_sum = (key_sum % u32::MAX + (u32::from(*byte) * (i as u32 + 1)) % u32::MAX) % u32::MAX;
    }
    key_sum
}
pub fn btree_malloc<T: Any>(size: usize) -> T {
    let ptr = Box::into_raw(vec![0; size]).into_boxed_slice();
    let ptr = ptr.as_mut_ptr() as *mut T;
    unsafe { Box::from_raw(ptr) }
}
pub fn btree_free<T: Any>(_ptr: &T) {
    // In Rust, memory management is handled automatically
}
```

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
        } else {
            self.node.as_mut().unwrap().add_node(n_node);
        }
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: vec![],
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(node) = &self.node {
            node.list_node_entries(&mut list);
        }
        list
    }
    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            self.node = Node::delete_node(&mut node, calc_key_hash(key, key_len), key.clone(), key_len);
        }
    }
    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }
    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        self.node.as_ref().and_then(|node| node.find_value(calc_key_hash(key, key_len), key.clone(), key_len))
    }
    pub fn free_tree(&mut self) {
        if let Some(node) = self.node.take() {
            node.free_node();
        }
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let mut node = Node {
            key_hash: 0,
            p_key: [0; BTREE_KEY_SIZE],
            key_len: 0,
            value: Value {
                value: vec![],
                len: 0,
            },
            child_left: None,
            child_right: None,
        };
        if key.len() <= BTREE_KEY_SIZE {
            node.p_key[..key.len()].copy_from_slice(&key);
        } else {
            node.p_key.copy_from_slice(&key[..BTREE_KEY_SIZE]);
        }
        node.key_hash = calc_key_hash(&key, key_len);
        node.key_len = key_len.min(BTREE_KEY_SIZE);
        node.value.value = value;
        node.value.len = value_len;
        Arc::new(node)
    }
    pub fn add_node(&mut self, n_node: Arc<Node>) {
        if n_node.key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
            } else {
                self.child_right.as_mut().unwrap().add_node(n_node);
            }
        } else if n_node.key_hash == self.key_hash && self.key_len == n_node.key_len && self.p_key[..self.key_len] == n_node.p_key[..self.key_len] {
            self.value = n_node.value.clone();
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
            } else {
                self.child_left.as_mut().unwrap().add_node(n_node);
            }
        }
    }
    pub fn free_node(&mut self) {
        if let Some(child_left) = self.child_left.take() {
            child_left.free_node();
        }
        if let Some(child_right) = self.child_right.take() {
            child_right.free_node();
        }
        self.value.value.clear();
    }
    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let mut current = root.clone();
        loop {
            match current.key_hash.cmp(&key_hash) {
                std::cmp::Ordering::Less => {
                    if let Some(ref mut child_right) = current.child_right {
                        current = child_right.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Greater => {
                    if let Some(ref mut child_left) = current.child_left {
                        current = child_left.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Equal => {
                    if current.key_len == key_len && current.p_key[..current.key_len] == key[..current.key_len] {
                        if current.child_left.is_none() {
                            let right_child = current.child_right.take();
                            return right_child;
                        } else if current.child_right.is_none() {
                            let left_child = current.child_left.take();
                            return left_child;
                        } else {
                            if let Some(mut successor) = Node::find_successor(&mut current.child_right.unwrap()).take() {
                                successor.child_left = current.child_left.take();
                                successor.child_right = current.child_right.take();
                                return Some(successor);
                            }
                        }
                    } else {
                        break;
                    }
                }
            }
        }
        Some(current)
    }
    pub fn get_node_count(&self) -> usize {
        let mut count = 1;
        if let Some(ref child_left) = self.child_left {
            count += child_left.get_node_count();
        }
        if let Some(ref child_right) = self.child_right {
            count += child_right.get_node_count();
        }
        count
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
        }
        if list.len < list.cap {
            list.entries.push(Entry {
                key: BTreeKey {
                    key: self.p_key[..self.key_len].to_vec(),
                    len: self.key_len,
                },
                value: self.value.clone(),
            });
            list.len += 1;
        }
        if let Some(ref child_right) = self.child_right {
            child_right.list_node_entries(list);
        }
    }
    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && self.key_len == key_len && self.p_key[..self.key_len] == key[..self.key_len] {
            Some(self.value.clone())
        } else if key_hash > self.key_hash {
            self.child_right.as_ref().and_then(|child_right| child_right.find_value(key_hash, key, key_len))
        } else {
            self.child_left.as_ref().and_then(|child_left| child_left.find_value(key_hash, key, key_len))
        }
    }
    fn find_successor(node: &mut Arc<Node>) -> Option<Arc<Node>> {
        let mut current = node.clone();
        while let Some(ref child_left) = current.child_left {
            current = child_left.clone();
        }
        Some(current)
    }
}
pub fn min_size(a: usize, b: usize) -> usize {
    a.min(b)
}
pub fn calc_key_hash(key: &Vec<u8>, key_len: usize) -> u32 {
    let mut key_sum = 0;
    for (i, byte) in key.iter().enumerate() {
        key_sum = (key_sum % u32::MAX + (u32::from(*byte) * (i as u32 + 1)) % u32::MAX) % u32::MAX;
    }
    key_sum
}
pub fn btree_malloc<T: Any>(size: usize) -> T {
    let ptr = Box::into_raw(vec![0; size]).into_boxed_slice();
    let ptr = ptr.as_mut_ptr() as *mut T;
    unsafe { Box::from_raw(ptr) }
}
pub fn btree_free<T: Any>(_ptr: &T) {
    // In Rust, memory management is handled automatically
}
```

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
        } else {
            self.node.as_mut().unwrap().add_node(n_node);
        }
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: vec![],
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(node) = &self.node {
            node.list_node_entries(&mut list);
        }
        list
    }
    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            self.node = Node::delete_node(&mut node, calc_key_hash(key, key_len), key.clone(), key_len);
        }
    }
    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }
    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        self.node.as_ref().and_then(|node| node.find_value(calc_key_hash(key, key_len), key.clone(), key_len))
    }
    pub fn free_tree(&mut self) {
        if let Some(node) = self.node.take() {
            node.free_node();
        }
    }
}
impl Node {
    pub fn new_node(key: Vec<u8>, key_len: usize, value: Vec<u8>, value_len: usize) -> Arc<Self> {
        let mut node = Node {
            key_hash: 0,
            p_key: [0; BTREE_KEY_SIZE],
            key_len: 0,
            value: Value {
                value: vec![],
                len: 0,
            },
            child_left: None,
            child_right: None,
        };
        if key.len() <= BTREE_KEY_SIZE {
            node.p_key[..key.len()].copy_from_slice(&key);
        } else {
            node.p_key.copy_from_slice(&key[..BTREE_KEY_SIZE]);
        }
        node.key_hash = calc_key_hash(&key, key_len);
        node.key_len = key_len.min(BTREE_KEY_SIZE);
        node.value.value = value;
        node.value.len = value_len;
        Arc::new(node)
    }
    pub fn add_node(&mut self, n_node: Arc<Node>) {
        if n_node.key_hash > self.key_hash {
            if self.child_right.is_none() {
                self.child_right = Some(n_node);
            } else {
                self.child_right.as_mut().unwrap().add_node(n_node);
            }
        } else if n_node.key_hash == self.key_hash && self.key_len == n_node.key_len && self.p_key[..self.key_len] == n_node.p_key[..self.key_len] {
            self.value = n_node.value.clone();
        } else {
            if self.child_left.is_none() {
                self.child_left = Some(n_node);
            } else {
                self.child_left.as_mut().unwrap().add_node(n_node);
            }
        }
    }
    pub fn free_node(&mut self) {
        if let Some(child_left) = self.child_left.take() {
            child_left.free_node();
        }
        if let Some(child_right) = self.child_right.take() {
            child_right.free_node();
        }
        self.value.value.clear();
    }
    pub fn delete_node(root: &mut Arc<Node>, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Arc<Node>> {
        let mut current = root.clone();
        loop {
            match current.key_hash.cmp(&key_hash) {
                std::cmp::Ordering::Less => {
                    if let Some(ref mut child_right) = current.child_right {
                        current = child_right.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Greater => {
                    if let Some(ref mut child_left) = current.child_left {
                        current = child_left.clone();
                    } else {
                        break;
                    }
                }
                std::cmp::Ordering::Equal => {
                    if current.key_len == key_len && current.p_key[..current.key_len] == key[..current.key_len] {
                        if current.child_left.is_none() {
                            let right_child = current.child_right.take();
                            return right_child;
                        } else if current.child_right.is_none() {
                            let left_child = current.child_left.take();
                            return left_child;
                        } else {
                            if let Some(mut successor) = Node::find_successor(&mut current.child_right.unwrap()).take() {
                                successor.child_left = current.child_left.take();
                                successor.child_right = current.child_right.take();
                                return Some(successor);
                            }
                        }
                    } else {
                        break;
                    }
                }
            }
        }
        Some(current)
    }
    pub fn get_node_count(&self) -> usize {
        let mut count = 1;
        if let Some(ref child_left) = self.child_left {
            count += child_left.get_node_count();
        }
        if let Some(ref child_right) = self.child_right {
            count += child_right.get_node_count();
        }
        count
    }
    pub fn list_node_entries(&self, list: &mut EntryList) {
        if let Some(ref child_left) = self.child_left {
            child_left.list_node_entries(list);
        }
        if list.len < list.cap {
            list.entries.push(Entry {
                key: BTreeKey {
                    key: self.p_key[..self.key_len].to_vec(),
                    len: self.key_len,
                },
                value: self.value.clone(),
            });
            list.len += 1;
        }
        if let Some(ref child_right) = self.child_right {
            child_right.list_node_entries(list);
        }
    }
    pub fn find_value(&self, key_hash: u32, key: Vec<u8>, key_len: usize) -> Option<Value> {
        if self.key_hash == key_hash && self.key_len == key_len && self.p_key[..self.key_len] == key[..self.key_len] {
            Some(self.value.clone())
        } else if key_hash > self.key_hash {
            self.child_right.as_ref().and_then(|child_right| child_right.find_value(key_hash, key, key_len))
        } else {
            self.child_left.as_ref().and_then(|child_left| child_left.find_value(key_hash, key, key_len))
        }
    }
    fn find_successor(node: &mut Arc<Node>) -> Option<Arc<Node>> {
        let mut current = node.clone();
        while let Some(ref child_left) = current.child_left {
            current = child_left.clone();
        }
        Some(current)
    }
}
pub fn min_size(a: usize, b: usize) -> usize {
    a.min(b)
}
pub fn calc_key_hash(key: &Vec<u8>, key_len: usize) -> u32 {
    let mut key_sum = 0;
    for (i, byte) in key.iter().enumerate() {
        key_sum = (key_sum % u32::MAX + (u32::from(*byte) * (i as u32 + 1)) % u32::MAX) % u32::MAX;
    }
    key_sum
}
pub fn btree_malloc<T: Any>(size: usize) -> T {
    let ptr = Box::into_raw(vec![0; size]).into_boxed_slice();
    let ptr = ptr.as_mut_ptr() as *mut T;
    unsafe { Box::from_raw(ptr) }
}
pub fn btree_free<T: Any>(_ptr: &T) {
    // In Rust, memory management is handled automatically
}
```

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
        } else {
            self.node.as_mut().unwrap().add_node(n_node);
        }
    }
    pub fn list_entries(&self) -> EntryList {
        let mut list = EntryList {
            entries: vec![],
            len: 0,
            cap: self.get_entry_count(),
        };
        if let Some(node) = &self.node {
            node.list_node_entries(&mut list);
        }
        list
    }
    pub fn remove_entry(&mut self, key: &Vec<u8>, key_len: usize) {
        if let Some(ref mut node) = self.node {
            self.node = Node::delete_node(&mut node, calc_key_hash(key, key_len), key.clone(), key_len);
        }
    }
    pub fn get_entry_count(&self) -> usize {
        self.node.as_ref().map_or(0, |node| node.get_node_count())
    }
    pub fn find_entry(&self, key: &Vec<u8>, key_len: usize) -> Option<Value> {
        self.node.as_ref().and_then(|node| node.find_value