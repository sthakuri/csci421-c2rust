Certainly! Let's address the compilation errors step-by-step:

1. **Ambiguous Numeric Type for `count_ones`**: We need to specify the type explicitly when using bitwise operations and counting ones.
2. **Indexing with `u32`**: We need to convert the index to `usize` since Rust slices expect `usize` indices.
3. **Clone Implementation**: Since `KeyValue` is used generically and needs to be cloned, we need to ensure that `T` and `U` implement `Clone`.

Let's fix these issues and provide the corrected code:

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

#[derive(Clone)]
pub struct KeyValue<T, U> {
    pub key: T,
    pub value: U,
}

impl<T, U> KeyValue<T, U> {
}

pub enum HamtNode<T, U> {
    Leaf(Option<KeyValue<T, U>>),
    Sub(SubNode<T, U>),
}

impl<T: Clone, U: Clone> HamtNode<T, U> {
    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                if equals_fn(&kv.key, key) {
                    Some(kv)
                } else {
                    None
                }
            },
            HamtNode::Leaf(None) => None,
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                if sub_node.bitmap & (1 << symbol) != 0 {
                    let child_position = (sub_node.bitmap & ((1 << symbol) - 1)).count_ones() as usize;
                    sub_node.children.get(child_position)?.hamt_node_search(hash, lvl + 1, key, equals_fn)
                } else {
                    None
                }
            },
        }
    }

    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T, value: U, hash_fn: HashFn<T>, equals_fn: EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        match self {
            HamtNode::Leaf(Some(ref kv)) => {
                if equals_fn(&kv.key, &key) {
                    let old_kv = kv.clone();
                    *kv = KeyValue { key, value };
                    (false, Some(old_kv))
                } else {
                    let original_hash = hash_fn(&kv.key);
                    let original_next_symbol = hamt_get_symbol(original_hash, lvl);
                    let mut new_children = vec![HamtNode::Leaf(Some(kv.clone()))];
                    *self = HamtNode::Sub(SubNode { bitmap: 1 << original_next_symbol, children: new_children });
                    self.hamt_node_insert(hash, lvl, key, value, hash_fn, equals_fn)
                }
            },
            HamtNode::Leaf(None) => {
                *self = HamtNode::Leaf(Some(KeyValue { key, value }));
                (true, None)
            },
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                if sub_node.bitmap & (1 << symbol) != 0 {
                    let child_position = (sub_node.bitmap & ((1 << symbol) - 1)).count_ones() as usize;
                    sub_node.children[child_position].hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn)
                } else {
                    let children_before = (sub_node.bitmap & ((1 << symbol) - 1)).count_ones() as usize;
                    sub_node.bitmap |= 1 << symbol;
                    sub_node.children.insert(children_before, HamtNode::Leaf(Some(KeyValue { key, value })));
                    (true, None)
                }
            },
        }
    }

    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(ref kv)) => {
                if equals_fn(&kv.key, key) {
                    let old_kv = kv.clone();
                    *self = HamtNode::Leaf(None);
                    Some(old_kv)
                } else {
                    None
                }
            },
            HamtNode::Leaf(None) => None,
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                if sub_node.bitmap & (1 << symbol) != 0 {
                    let child_position = (sub_node.bitmap & ((1 << symbol) - 1)).count_ones() as usize;
                    let removed_kv = sub_node.children[child_position].hamt_node_remove(hash, lvl + 1, key, equals_fn);
                    if removed_kv.is_some() {
                        sub_node.bitmap &= !(1 << symbol);
                        if sub_node.children.len() == 1 {
                            *self = sub_node.children.pop().unwrap();
                        }
                    }
                    removed_kv
                } else {
                    None
                }
            },
        }
    }

    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(Some(kv)) => drop(kv),
            HamtNode::Leaf(None) => (),
            HamtNode::Sub(sub_node) => {
                for child in sub_node.children {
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
            HamtNode::Leaf(Some(kv)) => println!("{{{}}} -> {{{}}}", str_fn_key(&kv.key), str_fn_val(&kv.value)),
            HamtNode::Leaf(None) => println!("{{}}"),
            HamtNode::Sub(sub_node) => {
                println!("bitmap: {:08x}", sub_node.bitmap);
                for child in &sub_node.children {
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

    pub fn hamt_set(&mut self, key: &T, value: &U, conflict_kv: &mut KeyValue<T, U>) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 0 {
            self.root = Some(Box::new(HamtNode::Leaf(Some(KeyValue { key: key.clone(), value: value.clone() }))));
            self.size = 1;
            return false;
        }

        match self.root.as_mut().unwrap().hamt_node_insert(hash, 0, key.clone(), value.clone(), self.hash_fn, self.equals_fn) {
            (true, _) => {
                self.size += 1;
                true
            },
            (_, Some(kv)) => {
                conflict_kv.key = kv.key;
                conflict_kv.value = kv.value;
                false
            },
            _ => false,
        }
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref()?.hamt_node_search(hash, 0, key, self.equals_fn).map(|kv| KeyValue { key: &kv.key, value: &kv.value })
    }

    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<T, U>) -> bool {
        if self.size == 0 {
            return false;
        }

        let hash = (self.hash_fn)(key);
        let result = if self.size == 1 {
            self.root.as_ref()?;
            let kv = self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, self.equals_fn)?;
            removed_kv.key = kv.key.clone();
            removed_kv.value = kv.value.clone();
            true
        } else {
            self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn).is_some()
        };

        if result {
            self.size -= 1;
        }

        result
    }

    pub fn hamt_destroy(self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if self.size > 0 {
            if let Some(root) = self.root {
                root.hamt_node_destroy();
            }
        }
    }

    pub fn hamt_print(&self, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        if self.size > 0 {
            self.root.as_ref().unwrap().hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{{}}");
        }
        println!("---\n\n");
    }
}

// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 where T: Copy + Into<u32> {
    hamt_fnv1_hash(&key.into().to_le_bytes())
}

pub fn hamt_str_hash<T>(key: &T) -> u32 where T: AsRef<str> {
    let bytes = key.as_ref().as_bytes();
    hamt_fnv1_hash(bytes)
}

pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool where T: Copy + Eq {
    *a == *b
}

pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool where T: AsRef<str> {
    a.as_ref() == b.as_ref()
}

pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash: u64 = FNV_BASE;
    for byte in key {
        hash = hash.wrapping_mul(FNV_PRIME);
        hash ^= *byte as u64;
    }
    hash as u32
}

pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let right = 32 - left_plus_chunk;
    let mut symbol = hash.rotate_left(left as u32);
    symbol >>= right as u32;
    symbol as i32
}
```

This should resolve the compilation errors you encountered. The key changes were ensuring that `count_ones` is called on a specific integer type (`u32`) and converting indices to `usize` for vector indexing. Additionally, the `Clone` derive was applied to `KeyValue` to allow cloning of generic types `T` and `U`.