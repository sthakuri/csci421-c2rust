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
    pub fn new(key: T, value: U) -> Self {
        KeyValue { key, value }
    }
}
pub enum HamtNode<T, U> {
    Leaf(Option<KeyValue<T, U>>),
    Sub(SubNode<T, U>),
}
impl<T, U> HamtNode<T, U> {
    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, key) => Some(kv),
            HamtNode::Sub(sub) => sub.children.get((hash >> (lvl * CHUNK_SIZE)) as usize & 0x1F).and_then(|child| child.hamt_node_search(hash, lvl + 1, key, equals_fn)),
            _ => None,
        }
    }
    pub fn hamt_node_insert(&mut self, hash: u32, lvl: i32, key: T, value: U, hash_fn: &HashFn<T>, equals_fn: &EqualsFn<T>) -> (bool, Option<KeyValue<T, U>>) {
        let mut inserted = false;
        let mut conflict_kv = None;
        match self {
            HamtNode::Leaf(Some(ref mut kv)) if equals_fn(&kv.key, &key) => {
                conflict_kv = Some(KeyValue::new(kv.key.take().unwrap(), kv.value.take().unwrap()));
                kv.key = Some(key);
                kv.value = Some(value);
            },
            HamtNode::Leaf(None) => {
                *self = HamtNode::Leaf(Some(KeyValue::new(key, value)));
                inserted = true;
            },
            HamtNode::Sub(sub) => {
                let pos = (hash >> (lvl * CHUNK_SIZE)) as usize & 0x1F;
                if sub.children.len() <= pos {
                    sub.children.resize(pos + 1, HamtNode::Leaf(None));
                }
                let (child_inserted, child_conflict_kv) = sub.children[pos].hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
                inserted = child_inserted;
                conflict_kv = child_conflict_kv;
            },
        }
        (inserted, conflict_kv)
    }
    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(ref mut kv)) if equals_fn(&kv.key, key) => {
                let res = Some(KeyValue::new(kv.key.take().unwrap(), kv.value.take().unwrap()));
                *self = HamtNode::Leaf(None);
                res
            },
            HamtNode::Sub(sub) => {
                let pos = (hash >> (lvl * CHUNK_SIZE)) as usize & 0x1F;
                if pos >= sub.children.len() {
                    return None;
                }
                let child_removed = sub.children[pos].hamt_node_remove(hash, lvl + 1, key, equals_fn);
                if child_removed.is_some() && sub.children.len() == 1 {
                    *self = sub.children.pop().unwrap();
                }
                child_removed
            },
            _ => None,
        }
    }
    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(_) => (),
            HamtNode::Sub(sub) => sub.children.into_iter().for_each(HamtNode::hamt_node_destroy),
        }
    }
    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        print!("{}{{", " ".repeat(lvl * 2));
        match self {
            HamtNode::Leaf(Some(kv)) => println!("{}}}", str_fn_key(&kv.key), str_fn_val(&kv.value)),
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
    pub fn new(bitmap: u32, children: Vec<HamtNode<T, U>>) -> Self {
        SubNode { bitmap, children }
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
            root: Some(Box::new(HamtNode::Sub(SubNode::new(0, vec![])))),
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
        let (inserted, conf_kv) = self.root.as_mut().unwrap().hamt_node_insert(hash, 0, key.take().unwrap(), value.take().unwrap(), &self.hash_fn, &self.equals_fn);
        if inserted {
            self.size += 1;
        }
        if let Some(kv) = conf_kv {
            conflict_kv.key.replace(kv.key.take().unwrap());
            conflict_kv.value.replace(kv.value.take().unwrap());
        }
        inserted
    }
    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, &self.equals_fn).map(|kv| KeyValue::new(&kv.key, &kv.value))
    }
    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<&mut T, &mut U>) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 1 {
            let kv = self.root.as_mut().unwrap().hamt_node_search(hash, 0, key, &self.equals_fn).unwrap();
            removed_kv.key.replace(kv.key.take().unwrap());
            removed_kv.value.replace(kv.value.take().unwrap());
            *self.root.as_mut().unwrap() = HamtNode::Leaf(None);
            self.size -= 1;
            return true;
        }
        if let Some(kv) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, &self.equals_fn) {
            removed_kv.key.replace(kv.key.take().unwrap());
            removed_kv.value.replace(kv.value.take().unwrap());
            self.size -= 1;
            return true;
        }
        false
    }
    pub fn hamt_destroy(self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if let Some(root) = self.root {
            root.hamt_node_destroy();
        }
    }
    pub fn hamt_print(&self, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        if self.size > 0 {
            self.root.as_ref().unwrap().hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{}", "{}\n---\n\n", "{");
        }
    }
}
// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 {
    let key = key as *const T as *const i32;
    unsafe { std::mem::transmute::<&i32, u32>(key) }
}
pub fn hamt_str_hash<T>(key: &T) -> u32 {
    let key = key as *const T as *const u8;
    let mut hash = FNV_BASE;
    unsafe {
        while *key != 0 {
            hash = hash.wrapping_mul(FNV_PRIME).wrapping_add(*key);
            key = key.add(1);
        }
    }
    hash
}
pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool {
    a == b
}
pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool {
    a == b
}
pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash = FNV_BASE;
    for byte in key {
        hash = hash.wrapping_mul(FNV_PRIME).wrapping_add(*byte);
    }
    hash
}
pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE;
    let left_plus_chunk = left + CHUNK_SIZE;
    let right = 32 - left_plus_chunk;
    if left_plus_chunk > 32 {
        right = 0;
    }
    let symbol = hash << left;
    symbol >> (right + left)
}
```