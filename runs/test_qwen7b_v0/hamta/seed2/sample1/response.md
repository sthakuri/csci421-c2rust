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
    pub fn new_leaf(value: Option<KeyValue<T, U>>) -> Self {
        HamtNode::Leaf(value)
    }

    pub fn new_sub(bitmap: u32, children: Vec<HamtNode<T, U>>) -> Self {
        HamtNode::Sub(SubNode { bitmap, children })
    }

    pub fn hamt_node_search(&self, hash: u32, lvl: i32, key: &T, equals_fn: &EqualsFn<T>) -> Option<&KeyValue<T, U>> {
        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, key) => Some(kv),
            HamtNode::Leaf(_) => None,
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let index = symbol as usize / CHUNK_SIZE;
                if sub.bitmap & (1 << symbol) != 0 {
                    sub.children[index].hamt_node_search(hash, lvl + 1, key, equals_fn)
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
        hash_fn: &HashFn<T>,
        equals_fn: &EqualsFn<T>,
    ) -> (bool, Option<KeyValue<T, U>>) {
        let mut replaced_conflict = None;
        let mut changed = false;
        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, &key) => {
                replaced_conflict = Some(KeyValue::new(kv.key.clone(), kv.value.clone()));
                kv.key = key;
                kv.value = value;
            },
            HamtNode::Leaf(_) => {
                let original_hash = hash_fn(&key);
                let original_next_symbol = hamt_get_symbol(original_hash, lvl);
                let new_children = vec![HamtNode::new_leaf(Some(KeyValue::new(key, value)))];
                self.sub.bitmap = 1 << original_next_symbol;
                self.sub.children = new_children;
                changed = true;
            },
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let index = symbol as usize / CHUNK_SIZE;
                if sub.bitmap & (1 << symbol) != 0 {
                    let (_, conflict) =
                        sub.children[index]
                            .hamt_node_insert(hash, lvl + 1, key, value, hash_fn, equals_fn);
                    replaced_conflict = conflict;
                } else {
                    let new_children = sub.children.clone();
                    let new_child = HamtNode::new_leaf(Some(KeyValue::new(key, value)));
                    sub.bitmap |= 1 << symbol;
                    sub.children.push(new_child);
                    changed = true;
                }
            },
        };
        (changed, replaced_conflict)
    }

    pub fn hamt_node_remove(
        &mut self,
        hash: u32,
        lvl: i32,
        key: &T,
        equals_fn: &EqualsFn<T>,
    ) -> Option<KeyValue<T, U>> {
        let mut removed = None;
        let mut changed = false;
        match self {
            HamtNode::Leaf(Some(kv)) if equals_fn(&kv.key, key) => {
                removed = Some(KeyValue::new(kv.key.clone(), kv.value.clone()));
                *self = HamtNode::new_leaf(None);
                changed = true;
            },
            HamtNode::Leaf(_) => (),
            HamtNode::Sub(sub) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let index = symbol as usize / CHUNK_SIZE;
                if sub.bitmap & (1 << symbol) != 0 {
                    let child = &mut sub.children[index];
                    if child.hamt_node_remove(hash, lvl + 1, key, equals_fn).is_some() {
                        changed = true;
                        sub.bitmap &= !(1 << symbol);
                        if sub.bitmap == 0 {
                            *self = HamtNode::new_leaf(child.hamt_node_take());
                        }
                    }
                }
            },
        };
        if changed {
            None
        } else {
            removed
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
            HamtNode::Leaf(Some(kv)) => println!(
                "{{{} -> {}}}",
                str_fn_key(&kv.key),
                str_fn_val(&kv.value)
            ),
            HamtNode::Sub(sub) => {
                println!("bitmap: {:08x}", sub.bitmap);
                for child in &sub.children {
                    child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
                }
            },
        }
    }

    pub fn hamt_node_take(&self) -> Option<KeyValue<T, U>> {
        if let HamtNode::Leaf(Some(kv)) = self {
            Some(kv.clone())
        } else {
            None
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
            root: Some(Box::new(HamtNode::new_leaf(None))),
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
        let mut current = self.root.as_mut().unwrap();
        let (mut changed, mut conflict) = current.hamt_node_insert(
            hash,
            0,
            key.take(),
            value.take(),
            &self.hash_fn,
            &self.equals_fn,
        );
        if let Some(conflicted_kv) = conflict {
            conflict_kv.key = conflicted_kv.key.take();
            conflict_kv.value = conflicted_kv.value.take();
        }
        if changed {
            self.size += 1;
            true
        } else {
            *key = conflicted_kv.key.take();
            *value = conflicted_kv.value.take();
            false
        }
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        let current = self.root.as_ref().unwrap();
        current
            .hamt_node_search(hash, 0, key, &self.equals_fn)
            .map(|kv| KeyValue::new(&kv.key, &kv.value))
    }

    pub fn hamt_remove(
        &mut self,
        key: &T,
        removed_kv: &mut KeyValue<&mut T, &mut U>,
    ) -> bool {
        let hash = (self.hash_fn)(key);
        let mut current = self.root.as_mut().unwrap();
        if let Some(removed) = current.hamt_node_remove(hash, 0, key, &self.equals_fn) {
            removed_kv.key = Some(removed.key.take());
            removed_kv.value = Some(removed.value.take());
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
        destroy_key(self.hash_fn);
        destroy_val(self.equals_fn);
    }

    pub fn hamt_print(&self, str_fn_key: &StrFn<T>, str_fn_val: &StrFn<U>) {
        if let Some(root) = &self.root {
            root.hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{}", "{}".to_string());
        }
        println!("---\n\n");
    }
}

// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32 {
    unimplemented!()
}

pub fn hamt_str_hash<T>(key: &T) -> u32 {
    unimplemented!()
}

pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool {
    unimplemented!()
}

pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool {
    unimplemented!()
}

pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash = FNV_BASE;
    for byte in key.iter() {
        hash ^= (*byte as u32) & 0xFF;
        hash *= FNV_PRIME;
    }
    hash
}

pub fn hamt_get_symbol(hash: u32, lvl: i32) -> i32 {
    let left = lvl * CHUNK_SIZE as i32;
    let left_plus_chunk = left + CHUNK_SIZE as i32;
    let right = 32 - left_plus_chunk;
    if left_plus_chunk > 32 {
        0
    } else {
        ((hash >> right) & ((1 << CHUNK_SIZE) - 1)) as i32
    }
}
```