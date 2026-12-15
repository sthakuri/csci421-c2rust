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
    arr: Vec<OpenEntry>,
    logger: Arc<Logger>,
}
impl OpenHashTable {
    pub fn new(initial_size: usize, logger: Arc<Logger>) -> Arc<RwLock<Self>> {
        let table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
            logger,
        };
        table.logger.insert_log(LogType::OpenHash, 5, format!("Creating a new table with max size = {}", initial_size));
        Arc::new(RwLock::new(table))
    }
    fn query(&self, key: &str) -> usize {
        let h = hash(key) % self.max_size;
        if self.arr[h].key.is_none() {
            h
        } else {
            let mut i = h;
            loop {
                i = (i + 1) % self.max_size;
                if self.arr[i].key.is_none() {
                    break;
                }
            }
            i
        }
    }
    pub fn insert(&mut self, key: &str, data: &str) {
        let index = self.query(key);
        self.arr[index].key = Some(key.to_string());
        self.arr[index].data = Some(data.to_string());
        self.cur_size += 1;

        if (self.cur_size as f32) / self.max_size as f32 > LOAD_FACTOR {
            self.resize();
        }
    }
    pub fn find(&self, key: &str) -> Option<&String> {
        if let Some(entry) = &self.arr[self.query(key)] {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }
        None
    }
    pub fn free_open_hash_table(&mut self) {
        // Implement if necessary
    }
    fn resize(&mut self) {
        self.max_size *= 2;
        let old_entries = std::mem::take(&mut self.arr);
        self.arr.resize(self.max_size, OpenEntry { key: None, data: None });

        for entry in old_entries {
            if let Some(key) = entry.key {
                self.insert(&key, entry.data.unwrap().as_str());
            }
        }
    }
}
