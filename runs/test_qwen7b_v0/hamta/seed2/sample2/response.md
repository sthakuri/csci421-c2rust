### FILE: src/hamta.rs

```rust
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
            HamtNode::Leaf(Some(kv)) => {
                if equals_fn(&kv.key, key) {
                    Some(kv)
                } else {
                    None
                }
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let mask = 1 << symbol;
                if sub.bitmap & mask != 0 {
                    let index = sub.children.len().leading_zeros() as usize + (CHUNK_SIZE - symbol as usize - 1);
                    sub.children[index].hamt_node_search(hash, lvl + 1, key, equals_fn)
                } else {
                    None
                }
            },
        }
    }
    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T,
        value: U, hash_fn: HashFn<T>, equals_fn: EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        let mut conflict_kv = None;
        let mut changed = false;
        match self {
            HamtNode::Leaf(Some(ref kv)) => {
                if equals_fn(&kv.key, &key) {
                    conflict_kv = Some(KeyValue::new(kv.key.clone(), kv.value.clone()));
                    self.set_value(&key, &value);
                } else {
                    let children = vec![HamtNode::Leaf(Some(KeyValue::new(kv.key.clone(), kv.value.clone()))), HamtNode::Leaf(Some(KeyValue::new(key, value)))];
                    let bitmap = 1 << hamt_get_symbol(hash, lvl);
                    *self = HamtNode::Sub(SubNode { bitmap, children });
                }
                changed = true;
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let mask = 1 << symbol;
                if sub.bitmap & mask == 0 {
                    let index = sub.children.len();
                    sub.children.push(HamtNode::Leaf(Some(KeyValue::new(key, value))));
                    let bitmap = sub.bitmap | mask;
                    sub.bitmap = bitmap;
                } else {
                    let index = sub.children.len().leading_zeros() as usize + (CHUNK_SIZE - symbol as usize - 1);
                    let (changed_inner, conflict_kv_inner) = sub.children[index].hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
                    if changed_inner {
                        sub.children[index] = HamtNode::Sub(SubNode { bitmap: 0, children: vec![] });
                    }
                    if let Some(conflict_kv_inner) = conflict_kv_inner {
                        conflict_kv = Some(conflict_kv_inner);
                    }
                    changed = changed_inner;
                }
            },
        }
        (changed, conflict_kv)
    }
    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<KeyValue<T, U>> {
        let mut removed_kv = None;
        match self {
            HamtNode::Leaf(Some(ref kv)) => {
                if equals_fn(&kv.key, key) {
                    removed_kv = Some(KeyValue::new(kv.key.clone(), kv.value.clone()));
                    *self = HamtNode::Leaf(None);
                }
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let mask = 1 << symbol;
                if sub.bitmap & mask != 0 {
                    let index = sub.children.len().leading_zeros() as usize + (CHUNK_SIZE - symbol as usize - 1);
                    let removed = sub.children[index].hamt_node_remove(hash, lvl + 1, key, equals_fn);
                    if let Some(removed) = removed {
                        removed_kv = Some(removed);
                    }
                    sub.children[index] = HamtNode::Sub(SubNode { bitmap: 0, children: vec![] });
                    sub.bitmap &= !mask;
                }
            },
        }
        removed_kv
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
        print!("{:indent$}", "", indent=lvl * 2);
        match self {
            HamtNode::Leaf(Some(kv)) => println!("{} -> {}", str_fn_key(&kv.key), str_fn_val(&kv.value)),
            HamtNode::Sub(sub) => {
                println!("bitmap: {:08x}", sub.bitmap);
                for child in &sub.children {
                    child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
                }
            },
        }
    }
    fn set_value(&mut self, key: &T, value: &U) {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                kv.key = key.clone();
                kv.value = value.clone();
            },
            _ => panic!("Internal error: set_value called on non-leaf node"),
        }
    }
}
pub struct SubNode<T, U> {
    pub bitmap: u32,
    pub children: Vec<HamtNode<T, U>>,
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
        let (changed, maybe_conflict_kv) = self.root.as_mut().unwrap().hamt_node_insert(hash, 0, key.take(), value.take(), self.hash_fn, self.equals_fn);
        if let Some(conflict_kv) = maybe_conflict_kv {
            conflict_kv.key = Some(key.take());
            conflict_kv.value = Some(value.take());
        }
        self.size += changed as i32;
        changed
    }
    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().and_then(|root| root.hamt_node_search(hash, 0, key, self.equals_fn))
            .map(|kv| KeyValue::new(&kv.key, &kv.value))
    }
    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<&mut T, &mut U>) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 1 {
            if let Some(root) = self.root.as_mut() {
                if let HamtNode::Leaf(Some(kv)) = root {
                    removed_kv.key = Some(kv.key.take());
                    removed_kv.value = Some(kv.value.take());
                    self.root = None;
                    self.size = 0;
                    return true;
                }
            }
        } else if let Some(removed) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn) {
            removed_kv.key = Some(removed.key);
            removed_kv.value = Some(removed.value);
            self.size -= 1;
            return true;
        }
        false
    }
    pub fn hamt_destroy(self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if let Some(root) = self.root {
            root.hamt_node_destroy();
        }
        drop(self);
    }
    pub fn hamt_print(&self, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        if let Some(root) = self.root.as_ref() {
            root.hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{}", "{}");
        }
        println!("---\n\n");
    }
}
// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 where T: Copy {
    unsafe { std::mem::transmute::<&T, u32>(key) }
}
pub fn hamt_str_hash<T>(key: &T) -> u32 where T: AsRef<str> {
    key.as_ref().as_bytes().iter().fold(FNV_BASE as u32, |hash, &byte| hash.wrapping_mul(FNV_PRIME as u32).wrapping_add(byte as u32))
}
pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool where T: Copy {
    *a == *b
}
pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool where T: AsRef<str> {
    a.as_ref() == b.as_ref()
}
pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    key.iter().fold(FNV_BASE as u32, |hash, &byte| hash.wrapping_mul(FNV_PRIME as u32).wrapping_add(byte as u32))
}
pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let right = 32 - left_plus_chunk;
    if left_plus_chunk > 32 {
        right = 0;
    }
    let symbol = (hash << left) >> (right + left);
    symbol as i32
}
```