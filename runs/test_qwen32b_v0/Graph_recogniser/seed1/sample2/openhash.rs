use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
use std::sync::{Arc, RwLock};

const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

pub struct OpenEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
}

pub struct OpenHashTable {
    cur_size: u32,
    max_size: u32,
    arr: Vec<OpenEntry>,
    logger: Logger,
}

impl OpenHashTable {
    pub fn new(initial_size: u32) -> Arc<RwLock<Self>> {
        let logger = Logger::new();
        let mut table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size as usize],
            logger,
        };
        table.logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));
        check!(initial_size != 0);
        check!(initial_size != crate::hash::POWER && initial_size != crate::hash::REHASHER);
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        self.logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key));
        check!(key != crate::hash::EMPTY_KEY.unwrap_or(""));
        let mut h = hash(key);
        loop {
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size, h));
            let entry = &self.arr[(h % self.max_size) as usize];
            let cur_key = entry.key;
            if cur_key == crate::hash::EMPTY_KEY || crate::hash::compare_keys(cur_key.unwrap_or(""), key) == std::cmp::Ordering::Equal {
                self.logger.insert_log(LogType::OpenHash, 0, format_args!("The cell is empty!"));
                return (h % self.max_size) as usize;
            }
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {}.", entry.key.unwrap_or(""), entry.data.unwrap_or("")));
            h = crate::hash::rehash(h);
        }
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {}, data = {}.", key, data));
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        check!((self.cur_size as f32 / self.max_size as f32) < LOAD_FACTOR + EPS);
        self.cur_size += 1;
        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            self.logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density is above the load factor. New max size is {}.", self.max_size));
            let old_arr = self.arr.clone();
            self.arr = vec![OpenEntry { key: None, data: None }; self.max_size as usize];
            for h in 0..self.max_size / 2 {
                let cur_key = old_arr[h as usize].key;
                if cur_key != crate::hash::EMPTY_KEY {
                    let idx = self.query(cur_key.unwrap_or(""));
                    self.arr[idx] = old_arr[h as usize];
                }
            }
        }
        let cell_idx = self.query(key);
        let cell = &mut self.arr[cell_idx];
        check!(cell.key == crate::hash::EMPTY_KEY);
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size));
        cell.key = Some(key);
        cell.data = Some(data);
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key));
        let cell_idx = self.query(key);
        let cell = &self.arr[cell_idx];
        check!(cell.key != crate::hash::EMPTY_KEY);
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {}.", cell.data.unwrap()));
        cell.data
    }

    pub fn free_open_hash_table(&mut self) {
        self.logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        // Memory management is handled by Rust's ownership system, no need to manually free memory.
    }
}
