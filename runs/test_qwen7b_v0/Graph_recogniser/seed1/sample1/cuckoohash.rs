use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::{hash, Hash};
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

        if cfg!(debug_assertions) {
            Logger::insert_log(LogType::CuckooHash, 5, format!("Creating a new table with max size = {}.", initial_size));
        }

        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        self.cur_size += 1;

        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
            self.resize();
        }

        let h = hash(key);
        let hh = h % self.max_size;

        if self.first_arr[hh as usize].key.is_none() {
            self.first_arr[hh as usize] = CuckooEntry {
                key: Some(key.to_string()),
                data: Some(data.to_string()),
                marker: self.cur_marker,
            };
        } else if self.second_arr[hh as usize].key.is_none() {
            self.second_arr[hh as usize] = CuckooEntry {
                key: Some(key.to_string()),
                data: Some(data.to_string()),
                marker: self.cur_marker,
            };
        } else {
            self.swap_key_data_entry(&mut key, &mut data, &mut self.first_arr[hh as usize]);
            self.first_arr[hh as usize].marker = self.cur_marker;

            if self.try_to_store(key, data, &mut self.second_arr[hh as usize]) {
                return;
            }

            self.swap_key_data_entry(&mut key, &mut data, &mut self.second_arr[hh as usize]);
            self.second_arr[hh as usize].marker = self.cur_marker;

            if self.try_to_store(key, data, &mut self.first_arr[hh as usize]) {
                return;
            }

            loop {
                self.swap_key_data_entry(&mut key, &mut data, &mut self.first_arr[hh as usize]);
                self.first_arr[hh as usize].marker = self.cur_marker;

                if self.try_to_store(key, data, &mut self.second_arr[hh as usize]) {
                    break;
                }

                self.swap_key_data_entry(&mut key, &mut data, &mut self.second_arr[hh as usize]);
                self.second_arr[hh as usize].marker = self.cur_marker;

                if self.try_to_store(key, data, &mut self.first_arr[hh as usize]) {
                    break;
                }
            }
        }

        if cfg!(debug_assertions) {
            Logger::insert_log(LogType::CuckooHash, 4, format!("Inserted key = {}, data = {}. Current size = {}, maximum size = {}", key, data, self.cur_size, self.max_size));
        }
    }

    pub fn find(&self, key: &str) -> Option<&str> {
        let h = hash(key);
        let hh = h % self.max_size;

        if let Some(ref entry) = self.first_arr[hh as usize].key {
            if entry == key {
                return self.first_arr[hh as usize].data.as_deref();
            }
        }

        if let Some(ref entry) = self.second_arr[hh as usize].key {
            if entry == key {
                return self.second_arr[hh as usize].data.as_deref();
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
        let old_first = std::mem::replace(&mut self.first_arr, vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize]);
        let old_second = std::mem::replace(&mut self.second_arr, vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize]);

        for entry in old_first.iter_mut().filter(|e| e.key.is_some()) {
            self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
        }

        for entry in old_second.iter_mut().filter(|e| e.key.is_some()) {
            self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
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
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();

        entry.key.replace(swap_key);
        entry.data.replace(swap_data);

        std::mem::swap(key, &mut swap_key);
        std::mem::swap(data, &mut swap_data);
    }
}
