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
            HamtNode::Leaf(_) => None,
            HamtNode::Sub(sub) => sub.hamt_node_search(hash, lvl, key, equals_fn),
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
        match self {
            HamtNode::Leaf(Some(ref mut kv)) if equals_fn(&kv.key, &key) => {
                let oldValue = kv.value.take();
                kv.value = Some(value);
                (false, oldValue.map(|old| KeyValue::new(old_key.clone(), old)))
            },
            HamtNode::Leaf(_) => {
                let mut newChildren = vec![HamtNode::default()];
                newChildren[0].set_leaf(KeyValue::new(key, value));
                self.set_sub(SubNode::new(newChildren));
                (true, None)
            },
            HamtNode::Sub(sub) => sub.hamt_node_insert(hash, lvl, key, value, hash_fn, equals_fn),
        }
    }

    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, key) => Some(kv.take().unwrap()),
            HamtNode::Leaf(_) => None,
            HamtNode::Sub(sub) => sub.hamt_node_remove(hash, lvl, key, equals_fn),
        }
    }

    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(Some(_)) => (),
            HamtNode::Leaf(None) => (),
            HamtNode::Sub(sub) => sub.hamt_node_destroy(),
        }
    }

    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        for _ in 0..lvl * 2 {
            print!(" ");
        }
        match self {
            HamtNode::Leaf(Some(kv)) => println!("{:?} -> {:?}", str_fn_key(&kv.key), str_fn_val(&kv.value)),
            HamtNode::Leaf(None) => println!("{}", "{}"),
            HamtNode::Sub(sub) => {
                sub.print(lvl + 1, str_fn_key, str_fn_val);
            },
        }
    }

    fn default() -> Self {
        HamtNode::Leaf(None)
    }

    fn set_leaf(&mut self, kv: KeyValue<T, U>) {
        *self = HamtNode::Leaf(Some(kv));
    }

    fn set_sub(&mut self, sub: SubNode<T, U>) {
        *self = HamtNode::Sub(sub);
    }
}

pub struct SubNode<T, U> {
    pub bitmap: u32,
    pub children: Vec<HamtNode<T, U>>,
}

impl<T, U> SubNode<T, U> {
    pub fn new(children: Vec<HamtNode<T, U>>) -> Self {
        let bitmap = children.iter().enumerate().fold(0, |acc, (i, _)| acc | (1 << (CHUNK_SIZE * i)));
        SubNode { bitmap, children }
    }

    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        let symbol = hash >> (lvl * CHUNK_SIZE);
        let mask = 1 << symbol;
        if self.bitmap & mask != 0 {
            let index = self.bitmap.trailing_zeros() / CHUNK_SIZE as u32;
            self.children[index as usize].hamt_node_search(hash, lvl + 1, key, equals_fn)
        } else {
            None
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
        let symbol = hash >> (lvl * CHUNK_SIZE);
        let mask = 1 << symbol;
        if self.bitmap & mask != 0 {
            let index = self.bitmap.trailing_zeros() / CHUNK_SIZE as u32;
            self.children[index as usize].hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn)
        } else {
            self.bitmap |= mask;
            let index = self.bitmap.trailing_zeros() / CHUNK_SIZE as u32;
            let mut new_children = self.children.clone();
            new_children.resize_with(index as usize + 1, Default::default);
            new_children[index as usize].set_leaf(KeyValue::new(key, value));
            self.children = new_children;
            (true, None)
        }
    }

    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<KeyValue<T, U>> {
        let symbol = hash >> (lvl * CHUNK_SIZE);
        let mask = 1 << symbol;
        if self.bitmap & mask != 0 {
            let index = self.bitmap.trailing_zeros() / CHUNK_SIZE as u32;
            if let Some(val) = self.children[index as usize].hamt_node_remove(hash, lvl + 1, key, equals_fn) {
                self.bitmap &= !mask;
                if self.bitmap == 0 {
                    return Some(val);
                }
                self.compress();
                return Some(val);
            }
        }
        None
    }

    pub fn hamt_node_destroy(self) {
        for child in self.children {
            child.hamt_node_destroy();
        }
    }

    pub fn print(&self, lvl: i32, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        for _ in 0..lvl * 2 {
            print!(" ");
        }
        println!("bitmap: {:08x}", self.bitmap);
        for child in &self.children {
            child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
        }
    }

    fn compress(&mut self) {
        let mut new_bitmap = 0;
        let mut new_children = vec![];
        for (index, child) in self.children.iter_mut().enumerate() {
            if child.is_some() {
                new_bitmap |= 1 << (index * CHUNK_SIZE);
                new_children.push(child.take().unwrap());
            }
        }
        self.bitmap = new_bitmap;
        self.children = new_children;
    }
}

impl<T, U> Option<HamtNode<T, U>> {
    fn take(&mut self) -> Option<HamtNode<T, U>> {
        std::mem::take(self)
    }
}

impl<T, U> HamtNode<T, U> {
    fn is_some(&self) -> bool {
        match self {
            HamtNode::Leaf(Some(_)) => true,
            HamtNode::Leaf(None) => false,
            HamtNode::Sub(_) => true,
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

    pub fn hamt_set(&mut self, key: &T, value: &U, conflict_kv: &mut KeyValue<&T, &U>) -> bool {
        let hash = (self.hash_fn)(key);
        let (inserted, conflict) = self.root.as_mut().unwrap().hamt_node_insert(
            hash,
            0,
            key.clone(),
            value.clone(),
            &self.hash_fn,
            &self.equals_fn,
        );
        if let Some(conf) = conflict {
            *conflict_kv = KeyValue::new(conf.key.clone(), conf.value.clone());
        }
        if inserted {
            self.size += 1;
        }
        inserted
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, &self.equals_fn).map(|kv| KeyValue::new(&kv.key, &kv.value))
    }

    pub fn hamt_remove(&mut self, key: &T, removed_kv: &mut KeyValue<&T, &U>) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 1 {
            if let Some(root_kv) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, &self.equals_fn) {
                removed_kv.key = &root_kv.key;
                removed_kv.value = &root_kv.value;
                self.root = Some(Box::new(HamtNode::Leaf(None)));
                self.size -= 1;
                return true;
            }
        } else if let Some(remove_kv) = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, &self.equals_fn) {
            removed_kv.key = &remove_kv.key;
            removed_kv.value = &remove_kv.value;
            self.size -= 1;
            return true;
        }
        false
    }

    pub fn hamt_destroy(self, destroy_key: impl Fn(T), destroy_val: impl Fn(U)) {
        self.root.unwrap().hamt_node_destroy();
    }

    pub fn hamt_print(&self, str_fn_key: StrFn<T>, str_fn_val: StrFn<U>) {
        if let Some(root) = &self.root {
            root.hamt_node_print(0, &str_fn_key, &str_fn_val);
        } else {
            println!("{}", "{}");
        }
        println!("{}", "---\n\n");
    }
}
```

This Rust version closely follows the structure and behavior of the provided C code while ensuring safety and adhering to Rust's ownership and borrowing rules.