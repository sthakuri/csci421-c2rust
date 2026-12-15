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

#[derive(Debug)]
pub struct KeyValue<T, U> {
    pub key: T,
    pub value: U,
}

impl<T, U> KeyValue<T, U> {}

#[derive(Debug)]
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
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let shifted = sub_node.bitmap >> symbol;
                let child_exists = shifted & 1 != 0;

                if child_exists {
                    let child_position = shifted.count_ones() - 1;
                    sub_node.children.get(child_position as usize)?.hamt_node_search(hash, lvl + 1, key, equals_fn)
                } else {
                    None
                }
            },
            _ => None,
        }
    }

    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T, value: U, hash_fn: HashFn<T>, equals_fn: EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                if equals_fn(&kv.key, &key) {
                    let old_kv = std::mem::replace(kv, KeyValue { key, value });
                    (false, Some(old_kv))
                } else {
                    let original_hash = hash_fn(&kv.key);
                    let original_next_symbol = hamt_get_symbol(original_hash, lvl);
                    let mut children = vec![HamtNode::Leaf(Some(std::mem::take(kv)))];
                    let symbol = hamt_get_symbol(hash, lvl);

                    if original_next_symbol < symbol {
                        children.insert(0, HamtNode::Leaf(Some(KeyValue { key, value })));
                    } else {
                        children.push(HamtNode::Leaf(Some(KeyValue { key, value })));
                    }

                    *self = HamtNode::Sub(SubNode { bitmap: 1 << original_next_symbol | 1 << symbol, children });
                    (true, None)
                }
            },
            HamtNode::Leaf(None) => {
                *self = HamtNode::Leaf(Some(KeyValue { key, value }));
                (true, None)
            },
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let shifted = sub_node.bitmap >> symbol;
                let child_exists = shifted & 1 != 0;

                if child_exists {
                    let child_position = shifted.count_ones() - 1;
                    let child = &mut sub_node.children[child_position as usize];
                    child.hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn)
                } else {
                    let symbol = hamt_get_symbol(hash, lvl);
                    let child_position = shifted.count_ones();
                    sub_node.children.insert(child_position as usize, HamtNode::Leaf(Some(KeyValue { key, value })));
                    sub_node.bitmap |= 1 << symbol;
                    (true, None)
                }
            },
        }
    }

    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                if equals_fn(&kv.key, key) {
                    Some(std::mem::take(kv))
                } else {
                    None
                }
            },
            HamtNode::Leaf(None) => None,
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let shifted = sub_node.bitmap >> symbol;
                let child_exists = shifted & 1 != 0;

                if child_exists {
                    let child_position = shifted.count_ones() - 1;
                    let child = &mut sub_node.children[child_position as usize];
                    let removed_kv = child.hamt_node_remove(hash, lvl + 1, key, equals_fn);

                    if let Some(kv) = &removed_kv {
                        sub_node.bitmap &= !(1 << symbol);
                        if sub_node.children.len() == 1 {
                            *self = HamtNode::Leaf(sub_node.children.pop());
                        } else {
                            sub_node.children.remove(child_position as usize);
                        }
                    }

                    removed_kv
                } else {
                    None
                }
            },
        }
    }

    pub fn hamt_node_destroy(self) {}

    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        for _ in 0..(lvl * 2) {
            print!(" ");
        }

        match self {
            HamtNode::Leaf(Some(kv)) => println!("{{{}}} -> {{{}}}", str_fn_key(&kv.key), str_fn_val(&kv.value)),
            HamtNode::Leaf(None) => println!("{}"),
            HamtNode::Sub(sub_node) => {
                println!("bitmap: {:08x}", sub_node.bitmap);
                for child in &sub_node.children {
                    child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
                }
            },
        }
    }
}

#[derive(Debug)]
pub struct SubNode<T, U> {
    pub bitmap: u32,
    pub children: Vec<HamtNode<T, U>>,
}

#[derive(Debug)]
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

    pub fn hamt_set(&mut self, key: T, value: U, conflict_kv: &mut KeyValue<T, U>) -> bool {
        let hash = (self.hash_fn)(&key);
        if self.size == 0 {
            *self.root.as_mut().unwrap() = HamtNode::Leaf(Some(KeyValue { key, value }));
            self.size = 1;
            return false;
        }

        let (inserted, old_kv) = self.root.as_mut().unwrap().hamt_node_insert(hash, 0, key, value, self.hash_fn, self.equals_fn);
        if let Some(kv) = old_kv {
            *conflict_kv = kv;
        }

        if inserted {
            self.size += 1;
        }

        !inserted
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().and_then(|root| root.hamt_node_search(hash, 0, key, self.equals_fn)).map(|kv| KeyValue { key: &kv.key, value: &kv.value })
    }

    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<T, U>) -> bool {
        if self.size == 0 {
            return false;
        }

        let hash = (self.hash_fn)(key);
        let removed = if self.size == 1 {
            let kv = self.root.take().unwrap();
            if let HamtNode::Leaf(Some(kv)) = kv {
                *removed_kv = kv;
                true
            } else {
                false
            }
        } else {
            self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn).map_or(false, |kv| {
                *removed_kv = kv;
                true
            })
        };

        if removed {
            self.size -= 1;
        }

        removed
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
            println!("{}");
        }
        println!("---\n\n");
    }
}

// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32
where
    T: std::fmt::Debug,
{
    let key_bytes = format!("{:?}", key).as_bytes();
    hamt_fnv1_hash(key_bytes)
}

pub fn hamt_str_hash<T>(key: &T) -> u32
where
    T: std::fmt::Display,
{
    let key_bytes = format!("{}", key).as_bytes();
    hamt_fnv1_hash(key_bytes)
}

pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool
where
    T: Eq,
{
    a == b
}

pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool
where
    T: PartialEq<str>,
{
    format!("{:?}", a) == format!("{:?}", b)
}

pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash = FNV_BASE as u32;
    for byte in key {
        hash = hash.wrapping_mul(FNV_PRIME as u32);
        hash ^= *byte as u32;
    }
    hash
}

pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let right = 32 - left_plus_chunk;
    let right = if left_plus_chunk > 32 { 0 } else { right };

    let symbol = (hash << left) >> (right + left);
    symbol as i32
}
```

This Rust translation maintains the structure and behavior of the original C code while adhering to safe Rust practices. It uses enums and structs to represent the different types of nodes in the hash array mapped trie and implements the necessary logic for insertion, search, removal, and printing.