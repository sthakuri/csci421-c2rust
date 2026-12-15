use crate::hash::{hash, rehash, Key, Data};
use crate::log::{LogType, Logger};
use crate::check;
use std::sync::{Arc, RwLock};

const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Clone)]
pub struct OpenEntry {
    key: Option<Key>,
    data: Option<Data>,
}

pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
    logger: Arc<Logger>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let logger = Logger::new();
        let mut table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
            logger: logger.clone(),
        };
        table.logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size).into());
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        self.logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key).into());
        check!(key != crate::hash::EMPTY_KEY.unwrap());
        let mut h = hash(key);
        loop {
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size as u32, h).into());
            let index = h % self.max_size as u32;
            let entry = &self.arr[index as usize];
            if let Some(cur_key) = entry.key {
                if cur_key == key {
                    self.logger.insert_log(LogType::OpenHash, 0, format_args!("The cell is empty!").into());
                    return index as usize;
                } else {
                    self.logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {:?}.", cur_key, entry.data).into());
                }
            } else {
                self.logger.insert_log(LogType::OpenHash, 0, format_args!("The cell is empty!").into());
                return index as usize;
            }
            h = rehash(h);
        }
    }

    pub fn insert(&mut self, key: Key, data: Data) {
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {}, data = {}.", key, data).into());
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        check!((self.cur_size as f32 / self.max_size as f32) < LOAD_FACTOR + EPS);
        self.cur_size += 1;
        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            self.logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density in above the load factor. New max size is {}.", self.max_size).into());
            let old_arr = self.arr.clone();
            self.arr = vec![OpenEntry { key: None, data: None }; self.max_size];
            for entry in old_arr {
                if let Some(k) = entry.key {
                    let index = self.query(k);
                    self.arr[index] = entry;
                }
            }
        }
        let index = self.query(key);
        let mut entry = self.arr[index].clone();
        check!(entry.key.is_none());
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size).into());
        entry.key = Some(key);
        entry.data = Some(data);
        self.arr[index] = entry;
    }

    pub fn find(&self, key: &str) -> Option<Data> {
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key).into());
        let index = self.query(key);
        let entry = &self.arr[index];
        check!(entry.key.is_some());
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {:?}.", entry.data).into());
        entry.data
    }

    pub fn free_open_hash_table(&mut self) {
        self.logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        self.arr.clear();
    }
}
