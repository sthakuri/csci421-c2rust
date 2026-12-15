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
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
}
impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
        }))
    }
    pub fn insert(&mut self, key: String, data: String) {
        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR + EPS {
            self.resize();
        }

        let key_clone = key.clone();
        let data_clone = data.clone();

        if !self.try_to_store(&key_clone, &data_clone, &mut self.get_first_entry(&key_clone)) {
            self.try_to_store(&key_clone, &data_clone, &mut self.get_second_entry(&key_clone));
        }

        self.cur_size += 1;
    }
    pub fn find(&self, key: &str) -> Option<&String> {
        match self.get_first_entry(key) {
            Some(entry) if entry.key.is_some() && entry.key.as_ref().unwrap() == key => Some(entry.data.as_ref().unwrap()),
            _ => self.get_second_entry(key).filter(|entry| entry.key.is_some() && entry.key.as_ref().unwrap() == key).map(|entry| entry.data.as_ref().unwrap()),
        }
    }
    fn resize(&mut self) {
        self.refill();
    }
    fn refill(&mut self) {
        let new_size = self.max_size * 2;
        self.recreate(new_size);
    }
    fn recreate(&mut self, new_size: u32) {
        let mut old_first_arr = std::mem::take(&mut self.first_arr);
        let mut old_second_arr = std::mem::take(&mut self.second_arr);

        self.max_size = new_size;
        self.first_arr.resize(new_size as usize, CuckooEntry { key: None, data: None, marker: 0 });
        self.second_arr.resize(new_size as usize, CuckooEntry { key: None, data: None, marker: 0 });

        for entry in old_first_arr.drain(..) {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }

        for entry in old_second_arr.drain(..) {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }
    fn get_first_entry(&self, key: &str) -> &mut CuckooEntry {
        let hash_value = hash(key);
        &mut self.first_arr[hash_value as usize % self.max_size as usize]
    }
    fn get_second_entry(&self, key: &str) -> &mut CuckooEntry {
        let hash_value = hash(key);
        &mut self.second_arr[hash_value as usize % self.max_size as usize]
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
    fn swap_key_data_entry(&mut self, key: &mut String, data: &mut String, entry: &mut CuckooEntry) {
        let temp_key = entry.key.take();
        let temp_data = entry.data.take();
        entry.key = Some(key.take());
        entry.data = Some(data.take());
        *key = temp_key.unwrap();
        *data = temp_data.unwrap();
    }
    pub fn free_cuckoo_hash_table(self) {}
}
