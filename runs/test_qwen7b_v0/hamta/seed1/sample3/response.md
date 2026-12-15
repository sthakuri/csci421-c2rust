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
    pub fn new(key: T, value: U) -> Self {
        KeyValue { key, value }
    }
}

#[derive(Debug)]
enum HamtNode<T, U> {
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
            HamtNode::Sub(sub_node) => sub_node.hamt_node_search(hash, lvl, key, equals_fn),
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
        let mut changed = false;
        let mut conflicting_key_value = None;

        match self {
            HamtNode::Leaf(Some(ref mut kv)) => {
                if equals_fn(&kv.key, &key) {
                    conflicting_key_value = Some(KeyValue::new(kv.key.take(), kv.value.take()));
                    kv.key = Some(key);
                    kv.value = Some(value);
                    changed = false;
                } else {
                    let original_hash = hash_fn(&kv.key.as_ref().unwrap());
                    let original_next_symbol = hamt_get_symbol(original_hash, lvl);

                    let mut new_children = vec![HamtNode::Leaf(None); 1];
                    new_children[0].insert(key, value, hash_fn, equals_fn, &mut conflicting_key_value);

                    self.sub.bitmap = 1 << original_next_symbol;
                    self.sub.children = new_children;
                    changed = true;
                }
            },
            HamtNode::Leaf(None) => {
                self.insert(key, value, hash_fn, equals_fn, &mut conflicting_key_value);
                changed = true;
            },
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let child_index = symbol as usize;
                let mut child_changed = false;
                let mut child_conflicting_key_value = None;

                if sub_node.children.len() <= child_index {
                    sub_node.children.resize(child_index + 1, HamtNode::Leaf(None));
                }

                let (child_changed, child_conflicting_key_value) =
                    sub_node.children[child_index].hamt_node_insert(
                        hash,
                        lvl + 1,
                        key,
                        value,
                        hash_fn,
                        equals_fn,
                    );

                if child_changed {
                    sub_node.children[child_index] = HamtNode::Leaf(None);
                    sub_node.children[child_index].insert(key, value, hash_fn, equals_fn, &mut conflicting_key_value);
                    changed = true;
                }

                if let Some(conflicting_key_value) = child_conflicting_key_value {
                    conflicting_key_value = Some(conflicting_key_value);
                }
            },
        }

        (changed, conflicting_key_value)
    }

    pub fn hamt_node_remove(&mut self, hash: u32, lvl: i32, key: &T, equals_fn: EqualsFn<T>) -> Option<KeyValue<T, U>> {
        let mut removed_key_value = None;

        match self {
            HamtNode::Leaf(Some(ref mut kv)) => {
                if equals_fn(&kv.key, key) {
                    removed_key_value = Some(KeyValue::new(kv.key.take(), kv.value.take()));
                }
            },
            HamtNode::Leaf(None) => {},
            HamtNode::Sub(sub_node) => {
                let symbol = hamt_get_symbol(hash, lvl);
                let child_index = symbol as usize;

                if child_index < sub_node.children.len() {
                    let mut child_removed_key_value = None;

                    if let Some(ref mut child_node) = sub_node.children[child_index] {
                        child_removed_key_value = child_node.hamt_node_remove(hash, lvl + 1, key, equals_fn);
                    }

                    if let Some(ref mut child_node) = sub_node.children[child_index] {
                        if child_node.is_empty() {
                            sub_node.children.remove(child_index);
                        } else {
                            let first_child = sub_node.children.remove(child_index).unwrap();
                            sub_node.children.push(first_child);
                        }
                    }

                    if let Some(ref mut child_node) = sub_node.children[child_index] {
                        child_node.insert(key, value, hash_fn, equals_fn, &mut removed_key_value);
                    }

                    if let Some(child_removed_key_value) = child_removed_key_value {
                        removed_key_value = Some(child_removed_key_value);
                    }
                }
            },
        }

        removed_key_value
    }

    pub fn hamt_node_destroy(self) {
        match self {
            HamtNode::Leaf(_) => (),
            HamtNode::Sub(sub_node) => {
                for child in sub_node.children {
                    child.hamt_node_destroy();
                }
            },
        }
    }

    pub fn hamt_node_print(&self, lvl: i32, str_fn_key: StrFn<&T>, str_fn_val: StrFn<&U>) {
        for _ in 0..lvl * 2 {
            print!(" ");
        }

        match self {
            HamtNode::Leaf(Some(kv)) => {
                println!("{{{}}} -> {{{}}}", str_fn_key(&kv.key), str_fn_val(&kv.value));
            },
            HamtNode::Leaf(None) => {
                println!("{}", "{}".repeat(lvl * 2));
            },
            HamtNode::Sub(sub_node) => {
                println!("bitmap: {:08x}", sub_node.bitmap);
                for child in &sub_node.children {
                    child.hamt_node_print(lvl + 1, str_fn_key, str_fn_val);
                }
            },
        }
    }

    fn insert(
        &mut self,
        key: T,
        value: U,
        hash_fn: HashFn<T>,
        equals_fn: EqualsFn<T>,
        conflicting_key_value: &mut Option<KeyValue<T, U>>,
    ) {
        let hash = hash_fn(&key);
        let symbol = hamt_get_symbol(hash, 0);
        let child_index = symbol as usize;

        if self.children.len() <= child_index {
            self.children.resize(child_index + 1, HamtNode::Leaf(None));
        }

        if let Some(ref mut child_node) = self.children[child_index] {
            let (changed, child_conflicting_key_value) = child_node.hamt_node_insert(
                hash,
                1,
                key,
                value,
                hash_fn,
                equals_fn,
            );

            if let Some(child_conflicting_key_value) = child_conflicting_key_value {
                conflicting_key_value.replace(child_conflicting_key_value);
            }

            if changed {
                self.children[child_index] = HamtNode::Leaf(None);
                self.children[child_index].insert(key, value, hash_fn, equals_fn, conflicting_key_value);
            }
        } else {
            self.children[child_index] = HamtNode::Leaf(Some(KeyValue::new(key, value)));
        }
    }

    fn is_empty(&self) -> bool {
        match self {
            HamtNode::Leaf(Some(_)) => false,
            HamtNode::Leaf(None) => true,
            HamtNode::Sub(sub_node) => sub_node.children.iter().all(|child| child.is_empty()),
        }
    }
}

#[derive(Debug)]
struct SubNode<T, U> {
    pub bitmap: u32,
    pub children: Vec<HamtNode<T, U>>,
}

impl<T, U> SubNode<T, U> {
    pub fn new(bitmap: u32) -> Self {
        SubNode {
            bitmap,
            children: vec![],
        }
    }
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
            root: Some(Box::new(HamtNode::Sub(SubNode::new(0)))),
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
        key: &T,
        value: &U,
        conflict_kv: &mut KeyValue<&T, &U>,
    ) -> bool {
        let hash = (self.hash_fn)(key);
        let (changed, conflicting_key_value) = self.root.as_mut().unwrap().hamt_node_insert(
            hash,
            0,
            key.clone(),
            value.clone(),
            self.hash_fn,
            self.equals_fn,
        );

        if let Some(conflicting_key_value) = conflicting_key_value {
            conflict_kv.key = conflicting_key_value.key;
            conflict_kv.value = conflicting_key_value.value;
        }

        self.size += if changed { 1 } else { 0 };
        changed
    }

    pub fn hamt_search(&self, key: &T) -> Option<KeyValue<&T, &U>> {
        let hash = (self.hash_fn)(key);
        self.root.as_ref().unwrap().hamt_node_search(hash, 0, key, self.equals_fn).map(|kv| KeyValue::new(&kv.key, &kv.value))
    }

    pub fn hamt_remove(
        &mut self,
        key: &T,
        removed_kv: &mut KeyValue<&T, &U>,
    ) -> bool {
        let hash = (self.hash_fn)(key);
        if self.size == 1 {
            removed_kv.key = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn).unwrap().key;
            removed_kv.value = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn).unwrap().value;
            self.size -= 1;
            return true;
        }

        let removed = self.root.as_mut().unwrap().hamt_node_remove(hash, 0, key, self.equals_fn);
        if let Some(removed) = removed {
            removed_kv.key = removed.key;
            removed_kv.value = removed.value;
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

    pub fn hamt_print(&self, str_fn_key: StrFn<&T>, str_fn_val: StrFn<&U>) {
        if let Some(root) = self.root {
            root.hamt_node_print(0, str_fn_key, str_fn_val);
        } else {
            println!("{}", "{}".repeat(0));
        }
    }
}

// Function Declarations
pub fn hamt_int_hash<T>(key: &T) -> u32
where
    T: Copy + Eq,
{
    *key as u32
}

pub fn hamt_str_hash<T>(key: &T) -> u32
where
    T: AsRef<str>,
{
    let bytes = key.as_ref().as_bytes();
    hamt_fnv1_hash(bytes)
}

pub fn hamt_int_equals<T>(a: &T, b: &T) -> bool
where
    T: Copy + PartialEq,
{
    *a == *b
}

pub fn hamt_str_equals<T>(a: &T, b: &T) -> bool
where
    T: AsRef<str>,
{
    a.as_ref() == b.as_ref()
}

pub fn hamt_fnv1_hash(key: &[u8]) -> u32 {
    let mut hash: u32 = FNV_BASE as u32;
    for byte in key.iter() {
        hash ^= *byte as u32;
        hash *= FNV_PRIME as u32;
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

    let symbol = (hash << left) >> (right + left);
    assert!(symbol < 32);
    symbol
}
```