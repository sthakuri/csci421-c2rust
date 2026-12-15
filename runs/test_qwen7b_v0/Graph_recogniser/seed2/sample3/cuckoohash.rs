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
        let mut table = CuckooHashTable {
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
        let first_entry = self.get_first_entry(&key);
        if first_entry.key.is_none() || first_entry.key.as_ref().unwrap() != &key {
            first_entry.key = Some(key.clone());
            first_entry.data = Some(data);
        } else {
            let second_entry = self.get_second_entry(&key);
            if second_entry.key.is_none() || second_entry.key.as_ref().unwrap() != &key {
                second_entry.key = Some(key.clone());
                second_entry.data = Some(data);
            } else {
                loop {
                    self.swap_key_data_entry(&mut key, &mut data, first_entry);
                    first_entry.marker += 1;
                    let second_entry = self.get_second_entry(&key);
                    if second_entry.marker == first_entry.marker {
                        self.refill();
                        break;
                    }
                    if second_entry.key.is_none() || second_entry.key.as_ref().unwrap() != &key {
                        second_entry.key = Some(key.clone());
                        second_entry.data = Some(data);
                        break;
                    }
                    self.swap_key_data_entry(&mut key, &mut data, second_entry);
                    second_entry.marker += 1;
                    let first_entry = self.get_first_entry(&key);
                    if first_entry.marker == second_entry.marker {
                        self.refill();
                        break;
                    }
                    if first_entry.key.is_none() || first_entry.key.as_ref().unwrap() != &key {
                        first_entry.key = Some(key.clone());
                        first_entry.data = Some(data);
                        break;
                    }
                }
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let first_entry = self.get_first_entry(key);
        if first_entry.key.is_some() && first_entry.key.as_ref().unwrap() == key {
            return first_entry.data.clone();
        }
        let second_entry = self.get_second_entry(key);
        if second_entry.key.is_some() && second_entry.key.as_ref().unwrap() == key {
            return second_entry.data.clone();
        }
        None
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        let old_first = std::mem::take(&mut self.first_arr);
        let old_second = std::mem::take(&mut self.second_arr);
        self.max_size = new_size;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];

        for entry in old_first.iter_mut() {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }

        for entry in old_second.iter_mut() {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.second_arr[hh as usize]
    }

    fn try_to_store(&mut self, key: String, data: String, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key.clone());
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

    pub fn free_cukoo_hash_table(self) {
        drop(self);
    }
}
