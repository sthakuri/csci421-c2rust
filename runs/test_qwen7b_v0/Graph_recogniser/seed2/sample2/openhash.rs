use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

pub struct OpenEntry {
    key: Option<String>,
    data: Option<String>,
}

pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: HashMap<Hash, OpenEntry>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: HashMap::with_capacity(initial_size),
        };
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> Hash {
        hash(key)
    }

    pub fn insert(&mut self, key: String, data: String) {
        if self.cur_size as f32 > self.max_size as f32 * LOAD_FACTOR {
            self.resize();
        }

        let h = self.query(&key);

        match self.arr.entry(h) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(OpenEntry {
                    key: Some(key),
                    data: Some(data),
                });
                self.cur_size += 1;
            }
            std::collections::hash_map::Entry::Occupied(_) => {
                // Handle collision here
                panic!("Collision handling not implemented");
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&String> {
        let h = self.query(key);
        if let Some(entry) = self.arr.get(&h) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }
        None
    }

    pub fn free_open_hash_table(&mut self) {
        // No-op in Rust
    }

    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        let old_arr = self.arr.clone();
        self.arr.clear();
        self.max_size = new_size;

        for (key, data) in old_arr {
            self.insert(key.into(), data.into());
        }
    }
}
