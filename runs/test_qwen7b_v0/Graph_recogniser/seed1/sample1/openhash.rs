use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::{hash, Hash};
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
    arr: Vec<OpenEntry>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        };

        if cfg!(debug_assertions) {
            Logger::insert_log(LogType::OpenHash, 5, format!("Creating a new table with max size = {}.", initial_size));
        }

        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        let h = hash(key);
        let hh = h % self.max_size as usize;

        if let Some(_) = self.arr[hh].key {
            hh
        } else {
            hh
        }
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        self.cur_size += 1;

        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
            self.resize();
        }

        let index = self.query(key);

        if self.arr[index].key.is_none() {
            self.arr[index] = OpenEntry {
                key: Some(key.to_string()),
                data: Some(data.to_string()),
            };
        } else {
            // Handle collision here (rehashing would go here)
        }

        if cfg!(debug_assertions) {
            Logger::insert_log(LogType::OpenHash, 4, format!("Inserted key = {}, data = {}. Current size = {}, maximum size = {}", key, data, self.cur_size, self.max_size));
        }
    }

    pub fn find(&self, key: &str) -> Option<&str> {
        let index = self.query(key);

        if let Some(ref entry) = self.arr[index].key {
            if entry == key {
                return self.arr[index].data.as_deref();
            }
        }

        None
    }

    pub fn free_open_hash_table(&mut self) {
        self.arr.clear();
        self.cur_size = 0;
    }

    fn resize(&mut self) {
        self.max_size *= 2;
        let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; self.max_size]);
        
        for entry in old_arr.iter_mut().filter(|e| e.key.is_some()) {
            self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
        }
    }
}
