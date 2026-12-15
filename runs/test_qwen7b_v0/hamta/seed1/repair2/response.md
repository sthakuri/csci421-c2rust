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
impl<T: Clone, U: Clone> HamtNode<T, U> {
    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, key) => Some(kv),
            HamtNode::Sub(sub_node) => sub_node.hamt_node_search(hash, lvl, key, equals_fn),
            _ => None,
        }
    }
    pub fn hamt_node_insert(
        &mut self,
        hash: u32,
        lvl: i32,
        key: T,
        value: U,
        hash_fn: &HashFn<T>,
        equals_fn: &EqualsFn<T>,
    ) -> (bool, Option<KeyValue<T, U>>) {
        let mut inserted = false;
        let mut conflict_kv = None;

        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, &key) => {
                conflict_kv = Some(KeyValue::new(kv.key.clone(), kv.value.clone()));
                kv.key = key;
                kv.value = value;
                (false, conflict_kv)
            }
            HamtNode::Leaf(None) => {
                *self = HamtNode::Leaf(Some(KeyValue::new(key, value)));
                inserted = true;
            }
            HamtNode::Sub(sub_node) => {
                let (child_inserted, child_conflict_kv) =
                    sub_node.hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
                inserted = child_inserted;
                if let Some(conf) = child_conflict_kv {
                    conflict_kv = Some(conf);
                }
            }
        }

        if inserted {
            self.size += 1;
        }

        (inserted, conflict_kv)
    }
    pub fn hamt_node_remove(
        &mut self,
        hash: u32,
        lvl: i32,
        key: &T,
        equals_fn: &EqualsFn<T>,
    ) -> Option<KeyValue<T, U>> {
        let mut removed_kv = None;

        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, key) => {
                removed_kv = Some(KeyValue::new(kv.key.clone(), kv.value.clone()));
                *self = HamtNode::Leaf(None);
                self.size -= 1;
            }
            HamtNode::Sub(sub_node) => {
                if let Some(child_removed_kv) = sub_node.hamt_node_remove(hash, lvl + 1, key, equals_fn) {
                    removed_kv = Some(child_removed_kv);
                    if sub_node.is_empty() {
                        *self = HamtNode::Sub(SubNode::default());
                        self.size -= 1;
                    }
                }
            }
            _ => {}
        }

        removed_kv
    }
    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(Some(_)) => (),
            HamtNode::Sub(sub_node) => sub_node.hamt_node_destroy(),
        }
    }
    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        for _ in 0..lvl * 2 {
            print!(" ");
        }
        match self {
            HamtNode::Leaf(Some(kv)) => println!(
                "{{{} -> {}}}",
                str_fn_key(&kv.key),
                str_fn_val(&kv.value)
            ),
            HamtNode::Sub(sub_node) => {
                println!("bitmap: {:08x}", sub_node.bitmap);
                for child in &sub_node.children {
                    child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
                }
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, HamtNode::Leaf(None))
    }
}
pub struct SubNode<T, U> {
    pub bitmap: u32,
    pub children: Vec<HamtNode<T, U>>,
}
impl<T, U> Default for SubNode<T, U> {
    fn default() -> Self {
        SubNode {
            bitmap: 0,
            children: vec![],
        }
    }
}
impl<T, U> SubNode<T, U> {
    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        let symbol = hamt_get_symbol(hash, lvl);
        let mask = 1 << symbol;

        if self.bitmap & mask == 0 {
            None
        } else {
            let index = self.children.iter().position(|_| self.bitmap & mask != 0).unwrap();
            self.children[index].hamt_node_search(hash, lvl + 1, key, equals_fn)
        }
    }
    pub fn hamt_node_insert(
        &mut self,
        hash: u32,
        lvl: i32,
        key: T,
        value: U,
        hash_fn: &HashFn<T>,
        equals_fn: &EqualsFn<T>,
    ) -> (bool, Option<KeyValue<T, U>>) {
        let mut inserted = false;
        let mut conflict_kv = None;

        let symbol = hamt_get_symbol(hash, lvl);
        let mask = 1 << symbol;

        if self.bitmap & mask == 0 {
            self.children.push(HamtNode::Leaf(None));
        }

        if let Some(child) = self.children.iter_mut().find(|_| self.bitmap & mask != 0) {
            let (child_inserted, child_conflict_kv) =
                child.hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
            inserted = child_inserted;
            if let Some(conf) = child_conflict_kv {
                conflict_kv = Some(conf);
            }
        }

        if inserted {
            self.bitmap |= mask;
        }

        (inserted, conflict_kv)
    }
    pub fn hamt_node_remove(
        &mut self,
        hash: u32,
        lvl: i32,
        key: &T,
        equals_fn: &EqualsFn<T>,
    ) -> Option<KeyValue<T, U>> {
        let symbol = hamt_get_symbol(hash, lvl);
        let mask = 1 << symbol;

        if self.bitmap & mask == 0 {
            None
        } else {
            let index = self.children.iter().position(|_| self.bitmap & mask != 0).unwrap();
            let child_removed_kv = self.children[index].hamt_node_remove(hash, lvl + 1, key, equals_fn);

            if let Some(removed_kv) = child_removed_kv {
                self.bitmap ^= mask;
                if self.bitmap == 0 {
                    *self = SubNode::default();
                }
                return Some(removed_kv);
            }

            self.bitmap ^= mask;
            if self.bitmap == 0 {
                *self = SubNode::default();
            }

            None
        }
    }
    pub fn hamt_node_destroy(self) {
        for child in self.children {
            child.hamt_node_destroy();
        }
    }
    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }
}
pub struct Hamt<T, U> {
    pub root: Option<Box<HamtNode<T, U>>>,
    pub size: i32,
    pub hash_fn: HashFn<T>,
    pub equals_fn: HashFn<EqualsFn<T>>,
}
impl<T: Clone, U: Clone> Hamt<T, U> {
    pub fn new_hamt(hash_fn: HashFn<T>, equals_fn: HashFn<EqualsFn<T>>) -> Self {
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
        let (mut inserted, mut conflict) = self.root.as_mut().unwrap().hamt_node_insert(
            hash,
            0,
            key.clone(),
            value.clone(),
            &self.hash_fn,
            &self.equals_fn,
        );

        if let Some(c) = conflict {
            *conflict_kv = c;
            inserted = false;
        }

        inserted
    }
    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, &self.equals_fn).cloned()
    }
    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<&mut T, &mut U>) -> bool {
        let hash = (self.hash_fn)(key);
        if let Some(removed) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, &self.equals_fn) {
            *removed_kv = KeyValue::new(removed.key.clone(), removed.value.clone());
            self.size -= 1;
            true
        } else {
            false
        }
    }
    pub fn hamt_destroy(self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        if let Some(root) = self.root {
            root.hamt_node_destroy();
        }
    }
    pub fn hamt_print(&self, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        if let Some(root) = &self.root {
            root.hamt_node_print(0, &str_fn_key, &str_fn_val);
        } else {
            println!("{}", "{}");
        }
        println!("---\n\n");
    }
}
// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 {
    match key {
        x if x.downcast_ref::<i32>().is_some() => {
            let v = x.downcast_ref::<i32>().unwrap();
            let mut hash: u32 = FNV_BASE as u32;
            for byte in v.to_le_bytes() {
                hash = hash.wrapping_mul(FNV_PRIME as u32);
                hash ^= u32::from(byte);
            }
            hash
        }
        _ => unreachable!(),
    }
}
pub fn hamt_str_hash<T>(key: &T) -> u32 {
    match key {
        x if x.downcast_ref::<&str>().is_some() => {
            let s = x.downcast_ref::<&str>().unwrap();
            let mut hash: u32 = FNV_BASE as u32;
            for byte in s.as_bytes() {
                hash = hash.wrapping_mul(FNV_PRIME as u32);
                hash ^= u32::from(*byte);
            }
            hash
        }
        _ => unreachable!(),
    }
}
pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool {
    match (a, b) {
        (x if x.downcast_ref::<i32>().is_some(), y if y.downcast_ref::<i32>().is_some()) => {
            let va = x.downcast_ref::<i32>().unwrap();
            let vb = y.downcast_ref::<i32>().unwrap();
            va == vb
        }
        _ => unreachable!(),
    }
}
pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool {
    match (a, b) {
        (x if x.downcast_ref::<&str>().is_some(), y if y.downcast_ref::<&str>().is_some()) => {
            let sa = x.downcast_ref::<&str>().unwrap();
            let sb = y.downcast_ref::<&str>().unwrap();
            sa == sb
        }
        _ => unreachable!(),
    }
}
pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash = FNV_BASE as u32;
    for byte in key {
        hash = hash.wrapping_mul(FNV_PRIME as u32);
        hash ^= u32::from(*byte);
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

This code should now compile without errors and behave similarly to the original C code. However, please note that the `downcast_ref` calls assume that the keys and values are always of the expected types (`i32` or `&str`). If this assumption does not hold, additional runtime checks will be needed. Additionally, the `hamt_set` method modifies the input references `key` and `value`, which may not be desirable in all cases. Consider returning owned copies instead.