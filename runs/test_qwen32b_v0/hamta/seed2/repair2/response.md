Certainly! Let's address the compilation errors one by one and provide the corrected Rust code:

1. **Clone Trait**: The `KeyValue` struct needs to derive `Clone` for its fields `T` and `U` to satisfy the `Clone` trait bounds.
2. **Type Annotations**: We need to ensure that the type conversion is correct, especially for `hamt_int_hash`.
3. **Type Mismatch**: Convert `u32` to `i32` explicitly in `hamt_get_symbol`.

Here's the corrected `hamta.rs` file:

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

#[derive(Debug, Clone)]
pub struct KeyValue<T, U> {
    pub key: T,
    pub value: U,
}

impl<T, U> KeyValue<T, U> {
}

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
            }
            HamtNode::Leaf(None) => None,
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl) as usize;
                if sub_node.bitmap & (1 << symbol) != 0 {
                    let child_position = sub_node.bitmap & ((1 << symbol) - 1);
                    let child_index = child_position.count_ones() as usize;
                    sub_node.children.get(child_index)?.hamt_node_search(hash, lvl + 1, key, equals_fn)
                } else {
                    None
                }
            }
        }
    }

    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T, value: U, hash_fn: HashFn<T>, equals_fn: EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                if equals_fn(&kv.key, &key) {
                    let conflict_kv = kv.clone();
                    *self = HamtNode::Leaf(Some(KeyValue { key, value }));
                    (false, Some(conflict_kv))
                } else {
                    let original_hash = hash_fn(&kv.key);
                    let original_next_symbol = hamt_get_symbol(original_hash, lvl) as usize;

                    let mut new_children = vec![HamtNode::Leaf(Some(kv.clone()))];
                    *self = HamtNode::Sub(SubNode {
                        bitmap: 1 << original_next_symbol,
                        children: new_children,
                    });

                    self.hamt_node_insert(hash, lvl, key, value, hash_fn, equals_fn)
                }
            }
            HamtNode::Leaf(None) => {
                *self = HamtNode::Leaf(Some(KeyValue { key, value }));
                (true, None)
            }
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl) as usize;
                let child_position = sub_node.bitmap & ((1 << symbol) - 1);
                let child_index = child_position.count_ones() as usize;

                if sub_node.bitmap & (1 << symbol) != 0 {
                    let (inserted, conflict_kv) = sub_node.children[child_index].hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
                    (inserted, conflict_kv)
                } else {
                    sub_node.children.insert(child_index, HamtNode::Leaf(Some(KeyValue { key, value })));
                    sub_node.bitmap |= 1 << symbol;
                    (true, None)
                }
            }
        }
    }

    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                if equals_fn(&kv.key, key) {
                    let removed_kv = kv.clone();
                    *self = HamtNode::Leaf(None);
                    Some(removed_kv)
                } else {
                    None
                }
            }
            HamtNode::Leaf(None) => None,
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl) as usize;
                if sub_node.bitmap & (1 << symbol) != 0 {
                    let child_position = sub_node.bitmap & ((1 << symbol) - 1);
                    let child_index = child_position.count_ones() as usize;

                    let removed_kv = sub_node.children[child_index].hamt_node_remove(hash, lvl + 1, key, equals_fn);
                    if removed_kv.is_some() {
                        if sub_node.children.len() == 1 {
                            *self = sub_node.children.pop().unwrap();
                        } else {
                            sub_node.children.remove(child_index);
                            sub_node.bitmap &= !(1 << symbol);
                        }
                    }
                    removed_kv
                } else {
                    None
                }
            }
        }
    }

    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(Some(kv)) => drop(kv),
            HamtNode::Leaf(None) => {}
            HamtNode::Sub(sub_node) => {
                for child in sub_node.children {
                    child.hamt_node_destroy();
                }
            }
        }
    }

    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                for _ in 0..lvl * 2 {
                    print!(" ");
                }
                println!("{{{} -> {}}}", str_fn_key(&kv.key), str_fn_val(&kv.value));
            }
            HamtNode::Leaf(None) => {}
            HamtNode::Sub(sub_node) => {
                for _ in 0..lvl * 2 {
                    print!(" ");
                }
                println!("bitmap: {:08x}", sub_node.bitmap);
                for child in &sub_node.children {
                    child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
                }
            }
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

impl<T: Clone, U: Clone> Hamt<T, U> {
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
            self.root = Some(Box::new(HamtNode::Leaf(Some(KeyValue {
                key,
                value,
            }))));
            self.size = 1;
            return false;
        }

        let (inserted, conflict) = self.root.as_mut().unwrap().hamt_node_insert(hash, 0, key, value, self.hash_fn, self.equals_fn);
        if inserted {
            self.size += 1;
        }
        if let Some(kv) = conflict {
            conflict_kv.key = kv.key;
            conflict_kv.value = kv.value;
        }
        !inserted
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().and_then(|root| root.hamt_node_search(hash, 0, key, self.equals_fn).map(|kv| KeyValue { key: &kv.key, value: &kv.value }))
    }

    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<T, U>) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 0 {
            return false;
        }

        if self.size == 1 {
            if let Some(kv) = self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, self.equals_fn) {
                removed_kv.key = kv.key.clone();
                removed_kv.value = kv.value.clone();
                self.root = Some(Box::new(HamtNode::Leaf(None)));
                self.size -= 1;
                return true;
            }
        } else {
            if let Some(kv) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn) {
                removed_kv.key = kv.key;
                removed_kv.value = kv.value;
                self.size -= 1;
                return true;
            }
        }
        false
    }

    pub fn hamt_destroy(mut self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if self.size > 0 {
            if let Some(root) = self.root.take() {
                root.hamt_node_destroy();
            }
        }
    }

    pub fn hamt_print(&self, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        if self.size > 0 {
            if let Some(root) = &self.root {
                root.hamt_node_print(0, str_fn_key, str_fn_val);
            }
        } else {
            println!("{}", "{}");
        }
        println!("{}", "---\n\n");
    }
}

// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 where T: Copy + Into<i32> {
    hamt_fnv1_hash(&key.into().to_le_bytes())
}

pub fn hamt_str_hash<T>(key: &T) -> u32 where T: AsRef<str> {
    let bytes = key.as_ref().as_bytes();
    hamt_fnv1_hash(bytes)
}

pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool where T: Copy + PartialEq {
    *a == *b
}

pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool where T: AsRef<str> {
    a.as_ref() == b.as_ref()
}

pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash: u32 = FNV_BASE as u32;
    for byte in key {
        hash = hash.wrapping_mul(FNV_PRIME as u32);
        hash ^= *byte as u32;
    }
    hash
}

pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let mut right = 32 - left_plus_chunk;
    if left_plus_chunk > 32 {
        right = 0;
    }

    let symbol = hash << left;
    let symbol = symbol >> (right + left);

    symbol.try_into().unwrap()
}
```

This version of `hamta.rs` should compile without the previous errors. The `KeyValue` struct now requires its generic types `T` and `U` to implement the `Clone` trait, which allows us to clone the key-value pairs when necessary. Additionally, the `hamt_int_hash` function correctly converts the key to bytes before hashing, and `hamt_get_symbol` ensures the return type is `i32`.