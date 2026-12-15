use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Clone)]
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
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 5, format!("Creating a new table with max size = {}", initial_size));
        
        CHECK!(initial_size >= 2);
        CHECK!(initial_size != 131 && initial_size != 171);

        Arc::new(RwLock::new(CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
        }))
    }

    pub fn insert(&mut self, key: String, data: String) {
        let mut logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 4, format!("Inserting key = {}, data = {}", key, data));
        
        if (1. + self.cur_size as f32) > self.max_size as f32 * LOAD_FACTOR {
            logger.insert_log(LogType::CuckooHash, 4, "Table fillness is above the load factor and it needs to be resized.");
            self.resize();
            logger.insert_log(LogType::CuckooHash, 2, format!("Finished with resizing, continuing with key = {}, data = {}", key, data));
        }

        self.cur_size += 1;
        let first_entry = self.get_first_entry(&key);
        if self.try_to_store(&key, &data, first_entry) {
            return;
        }

        let second_entry = self.get_second_entry(&key);
        if self.try_to_store(&key, &data, second_entry) {
            return;
        }

        loop {
            self.swap_key_data_entry(&mut key, &mut data, first_entry);
            first_entry.marker = self.cur_marker;

            let second_entry = self.get_second_entry(&key);
            if second_entry.marker == self.cur_marker {
                logger.insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.");
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(&key, &data, second_entry) {
                break;
            }

            self.swap_key_data_entry(&mut key, &mut data, second_entry);
            second_entry.marker = self.cur_marker;

            let first_entry = self.get_first_entry(&key);
            if first_entry.marker == self.cur_marker {
                logger.insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.");
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(&key, &data, first_entry) {
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 3, format!("Looking for key = {}", key));

        let entry = self.get_first_entry(key);
        if let Some(entry) = entry.key.as_ref() {
            if *entry == key {
                logger.insert_log(LogType::CuckooHash, 2, format!("The key is found in the first array. Returning data = {}", entry));
                return entry.clone();
            }
        }

        logger.insert_log(LogType::CuckooHash, 2, "The key is not found in the first array.");
        let entry = self.get_second_entry(key);
        if let Some(entry) = entry.key.as_ref() {
            if *entry == key {
                logger.insert_log(LogType::CuckooHash, 2, format!("The key is found in the second array. Returning data = {}", entry));
                return entry.clone();
            }
        }

        None
    }

    fn resize(&mut self) {
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 4, format!("Resizing the table with new max size = {}", self.max_size * 2));
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 4, format!("Refilling the table with new max size = {}", self.max_size + 1));
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 4, format!("Recreating the table with new max size = {}", new_size));
        CHECK!(new_size > 0);
        CHECK!((new_size as f32) * LOAD_FACTOR > self.cur_size as f32);

        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        self.max_size = new_size;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];

        for entry in old_first {
            if let Some(key) = entry.key {
                self.insert(key, entry.data.unwrap());
            }
        }

        for entry in old_second {
            if let Some(key) = entry.key {
                self.insert(key, entry.data.unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let logger = Logger::new();
        let h = hash(key);
        let hh = h % self.max_size;
        logger.insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h));
        &self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let logger = Logger::new();
        let h = hash(key);
        let hh = h % self.max_size;
        logger.insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h));
        &self.second_arr[hh as usize]
    }

    fn try_to_store(&mut self, key: &str, data: &str, entry: &CuckooEntry) -> bool {
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 0, format!("Trying to store key = {}, data = {}...", key, data));
        if entry.key.is_none() {
            logger.insert_log(LogType::CuckooHash, 0, "...success.");
            entry.key = Some(key.to_string());
            entry.data = Some(data.to_string());
            true
        } else {
            logger.insert_log(LogType::CuckooHash, 0, "...failure.");
            CHECK!(compare_keys(entry.key.as_ref().unwrap(), key) != 0);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut String, data: &mut String, entry: &CuckooEntry) {
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 2, format!("Swapping key = {}, data = {} with key = {}, data = {}.", key, data, entry.key.as_ref().unwrap(), entry.data.as_ref().unwrap()));
        CHECK!(key.len() > 0 && data.len() > 0 && entry.key.is_some() && entry.data.is_some());

        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(key.to_string());
        entry.data = Some(data.to_string());
        *key = swap_key;
        *data = swap_data;
    }

    pub fn free_cuckoo_hash_table(self) {}
}
