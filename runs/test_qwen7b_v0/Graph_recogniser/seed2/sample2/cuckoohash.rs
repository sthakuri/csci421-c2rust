use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

pub struct CuckooEntry {
    key: Option<String>,
    data: Option<String>,
    marker: u32,
}

pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: HashMap<u32, CuckooEntry>,
    second_arr: HashMap<u32, CuckooEntry>,
}

impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: HashMap::new(),
            second_arr: HashMap::new(),
        };

        if table.max_size < 2 {
            panic!("Initial size must be at least 2");
        }

        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: String, data: String) {
        if self.cur_size as f32 > self.max_size as f32 * LOAD_FACTOR {
            self.resize();
        }

        let h1 = hash(&key);
        let h2 = h1 ^ rehash(h1);

        match self.first_arr.entry(h1) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(CuckooEntry {
                    key: Some(key),
                    data: Some(data),
                    marker: self.cur_marker,
                });
                self.cur_size += 1;
            }
            std::collections::hash_map::Entry::Occupied(mut e) => {
                let entry = e.get_mut();
                if entry.key.as_ref().unwrap() == &key {
                    return;
                } else {
                    let (new_key, new_data) = (entry.key.take(), entry.data.take());
                    entry.marker = self.cur_marker;
                    self.insert(new_key.unwrap(), new_data.unwrap());
                    self.insert(key, data);
                }
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&String> {
        let h1 = hash(key);
        let h2 = h1 ^ rehash(h1);

        if let Some(entry) = self.first_arr.get(&h1) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }

        if let Some(entry) = self.second_arr.get(&h2) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }

        None
    }

    fn resize(&mut self) {
        self.refill();
    }

    fn refill(&mut self) {
        let new_size = self.max_size * 2;
        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();

        self.first_arr.clear();
        self.second_arr.clear();
        self.max_size = new_size;

        for (key, data) in old_first {
            self.insert(key.into(), data.into());
        }

        for (key, data) in old_second {
            self.insert(key.into(), data.into());
        }
    }

    fn recreate(&mut self, new_size: u32) {
        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();

        self.first_arr.clear();
        self.second_arr.clear();
        self.max_size = new_size;

        for (key, data) in old_first {
            self.insert(key.into(), data.into());
        }

        for (key, data) in old_second {
            self.insert(key.into(), data.into());
        }
    }

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let h1 = hash(key);
        self.first_arr.get(&h1).unwrap()
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let h2 = hash(key) ^ rehash(hash(key));
        self.second_arr.get(&h2).unwrap()
    }

    fn try_to_store(&mut self, key: String, data: String, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            false
        }
    }

    fn swap_key_data_entry(
        &mut self,
        key: &mut String,
        data: &mut String,
        entry: &mut CuckooEntry,
    ) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(key.take());
        entry.data = Some(data.take());
        *key = swap_key;
        *data = swap_data;
    }

    fn free_cukoo_hash_table(self) {
        // No-op in Rust
    }
}
