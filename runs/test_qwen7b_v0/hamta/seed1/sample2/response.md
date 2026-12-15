```rust
// FILE: src/hamta.rs
// Constants
pub const FNV_PRIME: u64 = 1099511628211;
pub const FNV_BASE: u64 = 14695981039346656037;
pub const HAMT_NODE_T_FLAG: u32 = 1;
pub const KEY_VALUE_T_FLAG: u32 = 0;
pub const CHUNK_SIZE: usize = 6;
// Type Definitions
pub type HashFn<T> = fn(&T) -> u32;
pub type EqualsFn<T> = fn(&T, &T) -> bool;
pub type StrFn<T> = fn(&T) -> String;
pub struct KeyValue<T, U> {
    pub key: T,
    pub value: U,
}
impl<T, U> KeyValue<T, U> {
    pub fn new(key: T, value: U) -> Self {
        KeyValue { key, value }
    }
}
pub enum HamtNode<T, U> {
    Leaf(Option<KeyValue<T, U>>),
    Sub(SubNode<T, U>),
}
impl<T, U> HamtNode<T, U> {
    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, key) => Some(kv),
            HamtNode::Leaf(_) => None,
            HamtNode::Sub(sub) => sub.children.iter().find_map(|child| child.hamt_node_search(hash, lvl + 1, key, equals_fn)),
        }
    }
    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T,
        value: U, hash_fn: HashFn<T>, equals_fn: EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        let mut changed = false;
        let mut conflict_kv = None;
        let mut new_child = Some(KeyValue::new(key, value));

        *self = match self {
            HamtNode::Leaf(Some(ref kv)) if equals_fn(&kv.key, &key) => {
                conflict_kv = Some(KeyValue::new(kv.key.clone(), kv.value.clone()));
                HamtNode::Leaf(new_child.take())
            },
            HamtNode::Leaf(_) => {
                changed = true;
                let mut children = vec![HamtNode::Leaf(None)];
                std::mem::swap(&mut children[0], self);
                children.push(HamtNode::Leaf(new_child.take()));
                HamtNode::Sub(SubNode::new(children))
            },
            HamtNode::Sub(sub) => {
                let pos = hamt_get_symbol(hash, lvl) as usize;
                if let Some(child) = sub.children.get_mut(pos) {
                    let (changed_sub, conflict) = child.hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
                    changed |= changed_sub;
                    conflict_kv = conflict.or(conflict_kv.take());
                } else {
                    let mut children = sub.children.clone();
                    children.resize(pos + 1, HamtNode::Leaf(None));
                    children[pos] = HamtNode::Leaf(new_child.take());
                    *self = HamtNode::Sub(SubNode::new(children));
                    changed = true;
                }
                *self
            },
        };
        (changed, conflict_kv)
    }
    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<KeyValue<T, U>> {
        let mut removed = None;
        if let HamtNode::Sub(sub) = self {
            let pos = hamt_get_symbol(hash, lvl) as usize;
            if let Some(child) = sub.children.get_mut(pos) {
                let removed_child = child.hamt_node_remove(hash, lvl + 1, key, equals_fn);
                if let Some(r) = removed_child {
                    removed = Some(r);
                }
                if sub.children.len() == 1 && removed.is_none() {
                    *self = sub.children.swap_remove(pos).unwrap();
                }
            }
        }
        removed
    }
    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(_) => (),
            HamtNode::Sub(sub) => {
                for child in sub.children {
                    child.hamt_node_destroy();
                }
            },
        }
    }
    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        for _ in 0..lvl * 2 {
            print!(" ");
        }
        match self {
            HamtNode::Leaf(Some(kv)) => println!("{{{} -> {}}}", str_fn_key(&kv.key), str_fn_val(&kv.value)),
            HamtNode::Leaf(None) => println!("{}", "{}"),
            HamtNode::Sub(sub) => {
                println!("bitmap: {:08x}", sub.bitmap);
                for child in &sub.children {
                    child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
                }
            },
        }
    }
}
pub struct SubNode<T, U> {
    pub bitmap: u32,
    pub children: Vec<HamtNode<T, U>>,
}
impl<T, U> SubNode<T, U> {
    pub fn new(children: Vec<HamtNode<T, U>>) -> Self {
        SubNode {
            bitmap: children.iter().enumerate()
                .filter_map(|(i, child)| if let HamtNode::Leaf(_) = child { Some(1 << i as u32) } else { None })
                .fold(0, |acc, x| acc | x),
            children,
        }
    }
}
pub struct Hamt<T, U> {
    pub root: Option<Box<HamtNode<T, U>>>,
    pub size: i32,
    pub hash_fn: HashFn<T>,
    pub equals_fn: EqualsFn<T>,
}
impl<T, U> Hamt<T, U> {
    pub fn new_hamt(hash_fn: HashFn<T>, equals_fn: EqualsFn<T>) -> Self {
        Hamt {
            root: Some(Box::new(HamtNode::Leaf(None))),
            size: 0,
            hash_fn,
            equals_fn,
        }
    }
    pub fn hamt_size(&self) -> i32 {
        self.size
    }
    pub fn hamt_set(&mut self, key: &mut T, value: &mut U, conflict_kv: &mut KeyValue<&mut T, &mut U>) -> bool {
        let hash = (self.hash_fn)(key);
        let (changed, conf) = self.root.as_mut().unwrap().hamt_node_insert(hash, 0, key.clone(), value.clone(), self.hash_fn, self.equals_fn);
        if let Some(c) = conf {
            *conflict_kv = c;
        }
        changed
    }
    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, self.equals_fn).cloned()
    }
    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<&mut T, &mut U>) -> bool {
        let hash = (self.hash_fn)(key);
        let removed = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn);
        if let Some(r) = removed {
            *removed_kv = KeyValue::new(r.key, r.value);
        }
        removed.is_some()
    }
    pub fn hamt_destroy(self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if let Some(root) = self.root {
            root.hamt_node_destroy();
        }
    }
    pub fn hamt_print(&self, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        if let Some(root) = &self.root {
            root.hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{}", "{}");
        }
        println!("---\n\n");
    }
}
// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 {
    let ptr = key as *const T as usize;
    let mut hash: u32 = FNV_BASE as u32;
    for byte in unsafe { core::slice::from_raw_parts(ptr as *const u8, std::mem::size_of::<T>()) } {
        hash ^= *byte as u32;
        hash *= FNV_PRIME as u32;
    }
    hash
}
pub fn hamt_str_hash<T>(key: &T) -> u32 {
    let s = key as &str;
    let mut hash: u32 = FNV_BASE as u32;
    for byte in s.bytes() {
        hash ^= byte as u32;
        hash *= FNV_PRIME as u32;
    }
    hash
}
pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool {
    *a == *b
}
pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool {
    a == b
}
pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash: u32 = FNV_BASE as u32;
    for byte in key {
        hash ^= *byte as u32;
        hash *= FNV_PRIME as u32;
    }
    hash
}
pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let right = 32 - left_plus_chunk;
    let symbol = (hash << left) >> (right + left);
    symbol as i32
}
```