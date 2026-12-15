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
        let table = Self {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
        };
        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: String, data: String) {
        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR {
            self.resize();
        }

        self.cur_size += 1;
        self.insert_with_resize(key, data);
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let first_entry = self.get_first_entry(key)?;
        if first_entry.key.as_ref().unwrap_or(&"".to_string()) == key {
            return first_entry.data.clone();
        }

        let second_entry = self.get_second_entry(key)?;
        if second_entry.key.as_ref().unwrap_or(&"".to_string()) == key {
            return second_entry.data.clone();
        }

        None
    }

    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        self.recreate(new_size);
    }

    fn refill(&mut self) {
        let new_size = self.max_size + 1;
        self.recreate(new_size);
    }

    fn recreate(&mut self, new_size: u32) {
        let mut old_first = std::mem::replace(&mut self.first_arr, vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize]);
        let mut old_second = std::mem::replace(&mut self.second_arr, vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize]);

        for entry in old_first.iter_mut() {
            if let Some(key) = entry.key.take() {
                self.insert_with_resize(key, entry.data.take().unwrap());
            }
        }

        for entry in old_second.iter_mut() {
            if let Some(key) = entry.key.take() {
                self.insert_with_resize(key, entry.data.take().unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> Option<&mut CuckooEntry> {
        let h = hash(key);
        let hh = h % self.max_size;
        Some(&mut self.first_arr[hh as usize])
    }

    fn get_second_entry(&self, key: &str) -> Option<&mut CuckooEntry> {
        let h = hash(key);
        let hh = h % self.max_size;
        Some(&mut self.second_arr[hh as usize])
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

    fn swap_key_data_entry(&mut self, key: &mut String, data: &mut String, entry: &mut CuckooEntry) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(std::mem::take(key));
        entry.data = Some(std::mem::take(data));
        *key = swap_key;
        *data = swap_data;
    }

    fn free_cukoo_hash_table(self) {}
}

fn insert_with_resize(&mut self, key: String, data: String) {
    loop {
        let first_entry = self.get_first_entry(&key).unwrap();
        if self.try_to_store(key, data, first_entry) {
            break;
        }

        let second_entry = self.get_second_entry(&key).unwrap();
        if self.try_to_store(key, data, second_entry) {
            break;
        }

        let first_entry = self.get_first_entry(&key).unwrap();
        self.swap_key_data_entry(&mut key, &mut data, first_entry);
        first_entry.marker = self.cur_marker;

        let second_entry = self.get_second_entry(&key).unwrap();
        if second_entry.marker == self.cur_marker {
            self.refill();
            self.insert_with_resize(key, data);
            break;
        }

        if self.try_to_store(key, data, second_entry) {
            break;
        }

        let second_entry = self.get_second_entry(&key).unwrap();
        self.swap_key_data_entry(&mut key, &mut data, second_entry);
        second_entry.marker = self.cur_marker;

        let first_entry = self.get_first_entry(&key).unwrap();
        if first_entry.marker == self.cur_marker {
            self.refill();
            self.insert_with_resize(key, data);
            break;
        }

        if self.try_to_store(key, data, first_entry) {
            break;
        }
    }
}
