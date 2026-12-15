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
                let index = ((sub.bitmap >> symbol) & 1).wrapping_sub(1);
                if index >= 0 && index < sub.children.len() as i32 {
                    sub.children[index as usize].hamt_node_search(hash, lvl + 1, key, equals_fn)
                } else {
                    None
                }
            },
        }
    }

    pub fn hamt_node_insert(
        &mut self,
        hash: u32,
        lvl: i32,
        key: T,
        value: U,
        hash_fn: HashFn<T>,
        equals_fn: EqualsFn<T>,
    ) -> (bool, Option<KeyValue<T, U>>) {
        match self {
            HamtNode::Leaf(Some(ref mut kv)) => {
                if equals_fn(&kv.key, &key) {
                    (false, Some(KeyValue::new(kv.key.take().unwrap(), kv.value.take().unwrap())))
                } else {
                    let original_hash = hash_fn(&kv.key);
                    let original_next_symbol = hamt_get_symbol(original_hash, lvl);
                    let new_children = vec![HamtNode::Leaf(Some(KeyValue::new(key, value)))];
                    let bitmap = 1 << original_next_symbol;
                    self.sub.children = new_children;
                    self.sub.bitmap = bitmap;
                    (true, None)
                }
            },
            HamtNode::Leaf(None) => {
                *self = HamtNode::Leaf(Some(KeyValue::new(key, value)));
                (true, None)
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let index = ((sub.bitmap >> symbol) & 1).wrapping_sub(1);
                if index >= 0 && index < sub.children.len() as i32 {
                    let (changed, kv) = sub.children[index as usize].hamt_node_insert(
                        hash,
                        lvl + 1,
                        key,
                        value,
                        hash_fn,
                        equals_fn,
                    );
                    if changed {
                        sub.bitmap |= 1 << symbol;
                    }
                    (changed, kv)
                } else {
                    let new_children = vec![HamtNode::Leaf(Some(KeyValue::new(key, value)))];
                    let bitmap = 1 << symbol;
                    sub.bitmap = bitmap;
                    sub.children = new_children;
                    (true, None)
                }
            },
        }
    }

    pub fn hamt_node_remove(
        &mut self,
        hash: u32,
        lvl: i32,
        key: &T,
        equals_fn: EqualsFn<T>,
    ) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(ref mut kv)) => {
                if equals_fn(&kv.key, key) {
                    let kv = KeyValue::new(kv.key.take().unwrap(), kv.value.take().unwrap());
                    *self = HamtNode::Leaf(None);
                    Some(kv)
                } else {
                    None
                }
            },
            HamtNode::Leaf(None) => None,
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let index = ((sub.bitmap >> symbol) & 1).wrapping_sub(1);
                if index >= 0 && index < sub.children.len() as i32 {
                    if let Some(kv) = sub.children[index as usize].hamt_node_remove(
                        hash,
                        lvl + 1,
                        key,
                        equals_fn,
                    ) {
                        let child_bitmap = sub.bitmap ^ (1 << symbol);
                        if child_bitmap == 0 {
                            *self = HamtNode::Leaf(Some(kv));
                        } else {
                            sub.bitmap = child_bitmap;
                        }
                        Some(kv)
                    } else {
                        None
                    }
                } else {
                    None
                }
            },
        }
    }

    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(_) => {},
            HamtNode::Sub(sub) => {
                for child in sub.children {
                    child.hamt_node_destroy();
                }
            },
        }
    }

    pub fn hamt_node_print(
        &self,
        lvl: i32,
        str_fn_key: StrFn<T>,
        str_fn_val: StrFn<U>,
    ) {
        for _ in 0..lvl * 2 {
            print!(" ");
        }
        match self {
            HamtNode::Leaf(Some(kv)) => println!(
                "{{{} -> {}}}",
                str_fn_key(&kv.key),
                str_fn_val(&kv.value)
            ),
            HamtNode::Sub(sub) => {
                println!("bitmap: {:08x}", sub.bitmap);
                for child in sub.children {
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

    pub fn hamt_set(
        &mut self,
        key: &mut T,
        value: &mut U,
        conflict_kv: &mut KeyValue<&mut T, &mut U>,
    ) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 0 {
            *self.root.as_mut().unwrap() = HamtNode::Leaf(Some(KeyValue::new(key.take().unwrap(), value.take().unwrap())));
            self.size += 1;
            return false;
        }
        let (inserted, kv) = self.root.as_mut().unwrap().hamt_node_insert(
            hash,
            0,
            key.take().unwrap(),
            value.take().unwrap(),
            self.hash_fn,
            self.equals_fn,
        );
        if inserted {
            self.size += 1;
        }
        if let Some(kv) = kv {
            *conflict_kv = KeyValue::new(kv.key.take().unwrap(), kv.value.take().unwrap());
        }
        !inserted
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().and_then(|root| root.hamt_node_search(hash, 0, key, self.equals_fn).map(|kv| KeyValue::new(&kv.key, &kv.value)))
    }

    pub fn hamt_remove(
        &mut self,
        key: &T,
        removed_kv: &mut KeyValue<&mut T, &mut U>,
    ) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 0 {
            return false;
        }
        if self.size == 1 {
            if let Some(root_kv) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn) {
                removed_kv.key = Box::new(root_kv.key);
                removed_kv.value = Box::new(root_kv.value);
                *self.root.as_mut().unwrap() = HamtNode::Leaf(None);
                self.size -= 1;
                return true;
            }
            return false;
        }
        if let Some(kv) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn) {
            removed_kv.key = Box::new(kv.key);
            removed_kv.value = Box::new(kv.value);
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
pub fn hamt_int_hash<T: std::hash::Hash>(key: &T) -> u32 {
    key.hasher().finish() as u32
}

pub fn hamt_str_hash<T: AsRef<str>>(key: &T) -> u32 {
    key.as_ref().to_string_lossy().chars().fold(FNV_BASE, |hash, c| {
        hash.wrapping_mul(FNV_PRIME).wrapping_add(c as u32)
    })
}

pub fn hamt_int_equals<T: PartialEq>(a: &T, b: &T) -> bool {
    a.eq(b)
}

pub fn hamt_str_equals<T: PartialEq>(a: &T, b: &T) -> bool {
    a.eq(b)
}

pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    key.iter().fold(FNV_BASE, |hash, &byte| {
        hash.wrapping_mul(FNV_PRIME).wrapping_add(byte as u32)
    })
}

pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let right = 32 - left_plus_chunk;
    if left_plus_chunk > 32 {
        right = 0;
    }

    let symbol = (hash << left) as i32;
    symbol >> (right + left)
}
```