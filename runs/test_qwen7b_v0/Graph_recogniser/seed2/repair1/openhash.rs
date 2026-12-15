use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Clone)]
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
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 5, format!("Creating a new table with max size = {}", initial_size));
        
        CHECK!(initial_size != 0);
        CHECK!(initial_size != 131 && initial_size != 718841);

        Arc::new(RwLock::new(OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        }))
    }

    fn query(&self, key: &str) -> usize {
        let logger = Logger::new();
        let h = hash(key);
        let hh = h % self.max_size as u32;
        logger.insert_log(LogType::OpenHash, 1, format!("Query in an with key = {}. Trying a cell with hash = {}({}).", key, hh, h));
        hh as usize
    }

    pub fn insert(&mut self, key: String, data: String) {
        let mut logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 4, format!("Trying to insert a key = {}, data = {}. Current size = {}, maximum size = {}", key, data, self.cur_size, self.max_size));
        
        if ((self.cur_size as f32) / self.max_size as f32) > LOAD_FACTOR {
            logger.insert_log(LogType::OpenHash, 4, "Table's density is above the load factor. New max size is {}", self.max_size * 2);
            self.max_size *= 2;
            let old_arr = self.arr.clone();
            self.arr = vec![OpenEntry { key: None, data: None }; self.max_size];

            for h in 0..self.max_size / 2 {
                if let Some(cur_key) = old_arr[h].key {
                    let idx = self.query(&cur_key);
                    self.arr[idx] = old_arr[h];
                }
            }
        }

        let idx = self.query(&key);
        if self.arr[idx].key.is_none() {
            self.arr[idx].key = Some(key);
            self.arr[idx].data = Some(data);
        } else {
            panic!("Collision occurred, need to implement proper collision resolution");
        }

        self.cur_size += 1;
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 2, format!("Looking for a key = {}.", key));

        let idx = self.query(key);
        if let Some(entry) = &self.arr[idx].key {
            if entry == key {
                logger.insert_log(LogType::OpenHash, 2, format!("Returning data = {}.", entry));
                return entry.clone();
            }
        }

        None
    }

    pub fn free_open_hash_table(&mut self) {}
}
