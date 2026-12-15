use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Debug)]
pub struct OpenEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
}

#[derive(Debug)]
pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
    logger: Logger,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Self {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));
        check!(initial_size != 0);
        check!(initial_size as u32 != crate::hash::POWER && initial_size as u32 != crate::hash::REHASHER);
        OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
            logger,
        }
    }

    fn query(&self, key: &str) -> usize {
        self.logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key));
        check!(key != crate::hash::EMPTY_KEY.unwrap_or(""));
        let mut h = hash(key);
        loop {
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size as u32, h));
            let entry = &self.arr[h % self.max_size];
            if let Some(cur_key) = entry.key {
                if cur_key == key || cur_key == crate::hash::EMPTY_KEY.unwrap_or("") {
                    self.logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                    return h % self.max_size;
                } else {
                    self.logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {}.", entry.key.unwrap(), entry.data.unwrap()));
                }
            } else {
                self.logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                return h % self.max_size;
            }
            h = crate::hash::rehash(h);
        }
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {} and data = {}.", key, data));
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        check!(((self.cur_size as f32) / (self.max_size as f32)) < (LOAD_FACTOR + EPS));
        self.cur_size += 1;
        if ((self.cur_size as f32) / (self.max_size as f32)) > LOAD_FACTOR {
            self.max_size *= 2;
            self.logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density is above the load factor. New max size is {}.", self.max_size));
            let old_arr = self.arr.clone();
            self.arr = vec![OpenEntry { key: None, data: None }; self.max_size];
            for h in 0..(old_arr.len()) {
                if let Some(cur_key) = old_arr[h].key {
                    let index = self.query(cur_key);
                    self.arr[index] = old_arr[h].clone();
                }
            }
        }
        let cell_index = self.query(key);
        let cell = &mut self.arr[cell_index];
        check!(cell.key.is_none());
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size));
        cell.key = Some(key);
        cell.data = Some(data);
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key));
        let cell_index = self.query(key);
        let cell = &self.arr[cell_index];
        check!(cell.key.is_some());
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {}.", cell.data.unwrap()));
        cell.data
    }

    pub fn free_open_hash_table(&mut self) {
        self.logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        self.arr.clear();
    }
}
