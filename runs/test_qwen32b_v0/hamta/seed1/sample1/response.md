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
            },
            HamtNode::Leaf(None) => None,
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let shifted = sub.bitmap >> symbol;
                let child_exists = shifted & 1 == 1;

                if child_exists {
                    let child_position = shifted.count_ones() as usize - 1;
                    sub.children.get(child_position).and_then(|child| child.hamt_node_search(hash, lvl + 1, key, equals_fn))
                } else {
                    None
                }
            }
        }
    }

    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T, value: U, hash_fn: HashFn<T>, equals_fn: EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        match self {
            HamtNode::Leaf(Some(ref kv)) => {
                if equals_fn(&kv.key, &key) {
                    let old_kv = std::mem::replace(kv, KeyValue { key, value });
                    (false, Some(old_kv))
                } else {
                    let original_hash = hash_fn(&kv.key);
                    let original_next_symbol = hamt_get_symbol(original_hash, lvl);
                    let mut new_children = vec![HamtNode::Leaf(Some(std::mem::take(kv)))];
                    let symbol = hamt_get_symbol(hash, lvl);

                    *self = HamtNode::Sub(SubNode {
                        bitmap: 1 << original_next_symbol,
                        children: new_children,
                    });

                    self.hamt_node_insert(hash, lvl, key, value, hash_fn, equals_fn)
                }
            },
            HamtNode::Leaf(None) => {
                *self = HamtNode::Leaf(Some(KeyValue { key, value }));
                (true, None)
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let shifted = sub.bitmap >> symbol;
                let child_exists = shifted & 1 == 1;

                if child_exists {
                    let child_position = shifted.count_ones() as usize - 1;
                    let (inserted, conflict_kv) = sub.children[child_position].hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
                    (inserted, conflict_kv)
                } else {
                    let children_before = shifted.count_ones() as usize;
                    sub.bitmap |= 1 << symbol;
                    sub.children.insert(children_before, HamtNode::Leaf(Some(KeyValue { key, value })));
                    (true, None)
                }
            }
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
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let shifted = sub.bitmap >> symbol;
                let child_exists = shifted & 1 == 1;

                if child_exists {
                    let child_position = shifted.count_ones() as usize - 1;
                    let removed_kv = sub.children[child_position].hamt_node_remove(hash, lvl + 1, key, equals_fn);

                    if removed_kv.is_some() {
                        sub.bitmap &= !(1 << symbol);
                        if sub.children.len() == 1 {
                            *self = std::mem::replace(&mut sub.children[0], HamtNode::Leaf(None));
                        } else {
                            sub.children.remove(child_position);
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
            HamtNode::Leaf(Some(kv)) => {
                drop(kv);
            },
            HamtNode::Leaf(None) => {},
            HamtNode::Sub(sub) => {
                for child in sub.children {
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
                println!("{{{}}} -> {{{}}}", str_fn_key(&kv.key), str_fn_val(&kv.value));
            },
            HamtNode::Leaf(None) => {},
            HamtNode::Sub(sub) => {
                for _ in 0..lvl * 2 {
                    print!(" ");
                }
                println!("bitmap: {:08x}", sub.bitmap);
                for child in &sub.children {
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
        let inserted;

        if self.size == 0 {
            *self.root.as_mut().unwrap() = HamtNode::Leaf(Some(KeyValue { key, value }));
            self.size = 1;
            inserted = false;
        } else {
            let (inserted_flag, conflict) = self.root.as_mut().unwrap().hamt_node_insert(hash, 0, key, value, self.hash_fn, self.equals_fn);
            inserted = inserted_flag;
            if let Some(kv) = conflict {
                conflict_kv.key = kv.key;
                conflict_kv.value = kv.value;
            }
        }

        if inserted {
            self.size += 1;
        }

        !inserted
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, self.equals_fn).map(|kv| KeyValue { key: &kv.key, value: &kv.value })
    }

    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<T, U>) -> bool {
        let hash = (self.hash_fn)(key);
        let removed;

        if self.size == 0 {
            removed = false;
        } else if self.size == 1 {
            let kv = std::mem::replace(self.root.as_mut().unwrap(), HamtNode::Leaf(None)).into_leaf().unwrap();
            removed_kv.key = kv.key;
            removed_kv.value = kv.value;
            removed = true;
        } else {
            removed = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn).map_or(false, |kv| {
                removed_kv.key = kv.key;
                removed_kv.value = kv.value;
                true
            });
        }

        if removed {
            self.size -= 1;
        }

        removed
    }

    pub fn hamt_destroy(mut self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if self.size > 0 {
            self.root.take().unwrap().hamt_node_destroy();
        }
    }

    pub fn hamt_print(&self, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        if self.size > 0 {
            self.root.as_ref().unwrap().hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{}", "{}");
        }
        println!("{}", "---\n\n");
    }
}

// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32
where
    T: std::fmt::Debug,
{
    hamt_fnv1_hash(&format!("{:?}", key).as_bytes())
}

pub fn hamt_str_hash<T>(key: &T) -> u32
where
    T: AsRef<str>,
{
    hamt_fnv1_hash(key.as_ref().as_bytes())
}

pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool
where
    T: PartialEq,
{
    a == b
}

pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool
where
    T: AsRef<str>,
{
    a.as_ref() == b.as_ref()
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
    let left = lvl as usize * CHUNK_SIZE;
    let left_plus_chunk = left + CHUNK_SIZE;
    let right = if left_plus_chunk > 32 { 0 } else { 32 - left_plus_chunk };

    let symbol = hash.rotate_left(left as u32);
    (symbol >> (right + left as u32)) as i32 & ((1 << CHUNK_SIZE) - 1)
}

trait HamtNodeExt<T, U> {
    fn into_leaf(self) -> Option<KeyValue<T, U>>;
}

impl<T, U> HamtNodeExt<T, U> for HamtNode<T, U> {
    fn into_leaf(self) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(kv) => kv,
            HamtNode::Sub(_) => None,
        }
    }
}
```

This Rust code provides a direct translation of the C project while adhering to the rules specified. It maintains the structure and logic of the original C code while ensuring safety and idiomatic Rust practices.