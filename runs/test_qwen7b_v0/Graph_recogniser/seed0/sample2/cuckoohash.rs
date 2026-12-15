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
    logger: Arc<Logger>,
}
impl CuckooHashTable {
    pub fn new(initial_size: usize, logger: Arc<Logger>) -> Arc<RwLock<Self>> {
        let mut table = CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: HashMap::new(),
            second_arr: HashMap::new(),
            logger,
        };
        table.logger.insert_log(LogType::CuckooHash, 5, format!("Creating a new table with max size = {}", initial_size));
        Arc::new(RwLock::new(table))
    }
    pub fn insert(&mut self, key: &str, data: &str) {
        self.cur_size += 1;
        if (self.cur_size as f32) / self.max_size as f32 > LOAD_FACTOR {
            self.resize();
        }

        let h1 = hash(key) % self.max_size;
        let h2 = hash(data) % self.max_size;
        let entry = CuckooEntry {
            key: Some(key.to_string()),
            data: Some(data.to_string()),
            marker: self.cur_marker,
        };

        if self.first_arr.entry(h1).or_insert(entry).key.is_none() {
            return;
        }

        if self.second_arr.entry(h2).or_insert(entry).key.is_none() {
            return;
        }

        self.refill();
        self.insert(key, data);
    }
    pub fn find(&self, key: &str) -> Option<&String> {
        if let Some(entry) = self.first_arr.get(&(hash(key) % self.max_size)) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }
        if let Some(entry) = self.second_arr.get(&(hash(key) % self.max_size)) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }
        None
    }
    fn resize(&mut self) {
        self.max_size *= 2;
        self.refill();
    }
    fn refill(&mut self) {
        let old_max_size = self.max_size / 2;
        let mut new_first_arr = HashMap::new();
        let mut new_second_arr = HashMap::new();

        for (_, entry) in &self.first_arr {
            if let Some(key) = entry.key.clone() {
                new_first_arr.insert(hash(&key) % self.max_size, entry.clone());
            }
        }

        for (_, entry) in &self.second_arr {
            if let Some(key) = entry.key.clone() {
                new_second_arr.insert(hash(&key) % self.max_size, entry.clone());
            }
        }

        self.first_arr = new_first_arr;
        self.second_arr = new_second_arr;
    }
    fn recreate(&mut self, new_size: u32) {
        self.max_size = new_size;
        self.refill();
    }
    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        &self.first_arr[&(hash(key) % self.max_size)]
    }
    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        &self.second_arr[&(hash(key) % self.max_size)]
    }
    fn try_to_store(&mut self, key: &str, data: &str, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key.to_string());
            entry.data = Some(data.to_string());
            true
        } else {
            false
        }
    }
    fn swap_key_data_entry(&mut self, key: &mut &str, data: &mut &str, entry: &mut CuckooEntry) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some((*key).to_string());
        entry.data = Some((*data).to_string());
        *key = swap_key;
        *data = swap_data;
    }
    fn free_cukoo_hash_table(self) {}
}
