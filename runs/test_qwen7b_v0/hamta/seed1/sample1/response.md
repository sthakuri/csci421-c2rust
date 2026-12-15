### FILE: src/hamta.rs
```rust
// Constants
pub const FNV_PRIME: u64 = 1099511628211;
pub const FNV_BASE: u64 = 14695981039346656037;
pub const HAMT_NODE_T_FLAG: u32 = 1;
pub const KEY_VALUE_T_FLAG: u32 = 0;
pub const CHUNK_SIZE: usize = 6;
// Type Definitions
pub type HashFn<T> = Box<dyn Fn(&T) -> u32>;
pub type EqualsFn<T> = Box<dyn Fn(&T, &T) -> bool>;
pub type StrFn<T> = Box<dyn Fn(&T) -> String>;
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
impl<T, U> HamtNode<T, U> {
    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) => {
                if (equals_fn)(kv.key.as_ref().unwrap(), key) {
                    Some(kv)
                } else {
                    None
                }
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                if (sub.bitmap & (1 << symbol)) != 0 {
                    let child_index = (sub.bitmap.count_ones() as usize) - 1;
                    sub.children[child_index].hamt_node_search(hash, lvl + 1, key, equals_fn)
                } else {
                    None
                }
            },
        }
    }
    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T,
        value: U, hash_fn: &HashFn<T>, equals_fn: &EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        let mut conflict_kv = None;
        let result = match self {
            HamtNode::Leaf(Some(ref kv)) => {
                if (equals_fn)(kv.key.as_ref().unwrap(), &key) {
                    conflict_kv = Some(KeyValue { key: kv.key.take().unwrap(), value: kv.value.take().unwrap() });
                    *self = HamtNode::Leaf(Some(KeyValue { key, value }));
                    true
                } else {
                    let original_hash = hash_fn(&kv.key.unwrap());
                    let original_next_symbol = hamt_get_symbol(original_hash, lvl);
                    let mut new_children = vec![HamtNode::Leaf(None)];
                    new_children.push(*self.clone());
                    self.sub.bitmap = 1 << original_next_symbol;
                    self.sub.children = new_children;
                    false
                }
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                if (sub.bitmap & (1 << symbol)) != 0 {
                    let child_index = (sub.bitmap.count_ones() as usize) - 1;
                    sub.children[child_index].hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn)
                } else {
                    sub.bitmap |= 1 << symbol;
                    let mut new_children = vec![HamtNode::Leaf(None); sub.children.len() + 1];
                    new_children[..sub.children.len()].copy_from_slice(&sub.children);
                    new_children[sub.children.len()] = HamtNode::Leaf(Some(KeyValue { key, value }));
                    sub.children = new_children;
                    false
                }
            },
        };
        (result, conflict_kv)
    }
    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(ref kv)) => {
                if (equals_fn)(kv.key.as_ref().unwrap(), key) {
                    let mut removed_kv = KeyValue { key: kv.key.take().unwrap(), value: kv.value.take().unwrap() };
                    *self = HamtNode::Leaf(None);
                    Some(removed_kv)
                } else {
                    None
                }
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                if (sub.bitmap & (1 << symbol)) != 0 {
                    let child_index = (sub.bitmap.count_ones() as usize) - 1;
                    sub.children[child_index].hamt_node_remove(hash, lvl + 1, key, equals_fn)
                } else {
                    None
                }
            },
        }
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
    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        for _ in 0..lvl * 2 {
            print!(" ");
        }
        match self {
            HamtNode::Leaf(Some(kv)) => {
                println!("{:?} -> {:?}", str_fn_key(&kv.key), str_fn_val(&kv.value));
            },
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
        if self.root.is_none() {
            *self.root = Some(Box::new(HamtNode::Leaf(Some(KeyValue { key: std::mem::take(key), value: std::mem::take(value) }))));
            self.size += 1;
            return false;
        }
        let (inserted, maybe_conflict) = self.root.as_mut().unwrap().hamt_node_insert(hash, 0, std::mem::replace(key, Default::default()), std::mem::replace(value, Default::default()), &self.hash_fn, &self.equals_fn);
        if let Some(conflict) = maybe_conflict {
            conflict_kv.key = &mut conflict.key;
            conflict_kv.value = &mut conflict.value;
        }
        if inserted {
            self.size += 1;
        }
        inserted
    }
    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        if self.root.is_none() {
            return None;
        }
        self.root.as_ref().unwrap().hamt_node_search((self.hash_fn)(key), 0, key, &self.equals_fn).map(|kv| KeyValue { key: &kv.key, value: &kv.value })
    }
    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<&mut T, &mut U>) -> bool {
        let hash = (self.hash_fn)(key);
        if self.root.is_none() {
            return false;
        }
        let removed = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, &self.equals_fn);
        if removed {
            self.size -= 1;
            if self.size == 0 {
                self.root = None;
            } else {
                let root_kv = self.root.as_mut().unwrap().hamt_node_search(hash, 0, key, &self.equals_fn).unwrap();
                removed_kv.key = &mut root_kv.key;
                removed_kv.value = &mut root_kv.value;
                *self.root.as_mut().unwrap() = HamtNode::Leaf(None);
            }
        }
        removed
    }
    pub fn hamt_destroy(mut self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if let Some(root) = self.root.take() {
            root.hamt_node_destroy();
        }
    }
    pub fn hamt_print(&self, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        if let Some(root) = &self.root {
            root.hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{}", "{}");
        }
        println!("---\n\n");
    }
}
// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 where T: AsRef<libc::c_int> {
    key.as_ref() as u32
}
pub fn hamt_str_hash<T>(key: &T) -> u32 where T: AsRef<str> {
    let bytes = key.as_ref().as_bytes();
    let mut hash = FNV_BASE;
    for byte in bytes {
        hash *= FNV_PRIME;
        hash ^= *byte as u32;
    }
    hash
}
pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool where T: AsRef<libc::c_int> {
    a.as_ref() == b.as_ref()
}
pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool where T: AsRef<str> {
    a.as_ref() == b.as_ref()
}
pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash = FNV_BASE;
    for byte in key {
        hash *= FNV_PRIME;
        hash ^= *byte as u32;
    }
    hash
}
pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let right = 32 - left_plus_chunk;
    if left_plus_chunk > 32 {
        right = 0;
    }
    let symbol = hash << left;
    let symbol = symbol >> (right + left);
    symbol as i32
}
```