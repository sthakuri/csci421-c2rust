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
        let table_ref = Arc::new(RwLock::new(table));
        check!(initial_size >= 2);
        check!(initial_size != super::POWER && initial_size != super::REHASHER);
        if (initial_size as f32) * LOAD_FACTOR + EPS > 0.0 {
            let mut table = table_ref.write().unwrap();
            table.recreate(initial_size as u32 * 2);
        }
        table_ref
    }
    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        let hash_value = hash(key);
        let hh = hash_value % self.max_size;
        let entry = CuckooEntry {
            key: Some(key.to_string()),
            data: Some(data.to_string()),
            marker: self.cur_marker,
        };
        if self.first_arr.insert(hh, entry).is_none() {
            return;
        }
        self.cur_size += 1;
        self.resize();
    }
    pub fn find(&self, key: &str) -> Option<&'static str> {
        let hash_value = hash(key);
        let hh = hash_value % self.max_size;
        if let Some(entry) = self.first_arr.get(&hh) {
            if entry.key.as_deref() == Some(key) {
                return entry.data.as_deref();
            }
        }
        if let Some(entry) = self.second_arr.get(&hh) {
            if entry.key.as_deref() == Some(key) {
                return entry.data.as_deref();
            }
        }
        None
    }
    fn resize(&mut self) {
        self.refill();
    }
    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }
    fn recreate(&mut self, new_size: u32) {
        let old_first = std::mem::take(&mut self.first_arr);
        let old_second = std::mem::take(&mut self.second_arr);
        for (_, entry) in old_first.into_iter() {
            if let Some(key) = entry.key {
                let hh = hash(&key) % new_size;
                self.first_arr.insert(hh, entry);
            }
        }
        for (_, entry) in old_second.into_iter() {
            if let Some(key) = entry.key {
                let hh = hash(&key) % new_size;
                self.second_arr.insert(hh, entry);
            }
        }
        self.max_size = new_size;
    }
    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let hash_value = hash(key);
        let hh = hash_value % self.max_size;
        self.first_arr.get(&hh).unwrap()
    }
    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let hash_value = hash(key);
        let hh = hash_value % self.max_size;
        self.second_arr.get(&hh).unwrap()
    }
    fn try_to_store(&mut self, key: &'static str, data: &'static str, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key.to_string());
            entry.data = Some(data.to_string());
            true
        } else {
            false
        }
    }
    fn swap_key_data_entry(&mut self, key: &mut &'static str, data: &mut &'static str, entry: &mut CuckooEntry) {
        let temp_key = entry.key.take();
        let temp_data = entry.data.take();
        entry.key = Some(key.to_string());
        entry.data = Some(data.to_string());
        *key = &temp_key.unwrap()[..]; // Borrow the string slice
        *data = &temp_data.unwrap()[..]; // Borrow the string slice
    }
    pub fn free_cuckoo_hash_table(self) {
        drop(self);
    }
}
