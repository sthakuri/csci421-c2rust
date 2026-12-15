use crate::log::{LogType, Logger};
use crate::check::{check, debugin};
use crate::hash::{hash, rehash};
use std::sync::{Arc, RwLock};
use std::fmt;

const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Clone)]
pub struct OpenEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
}

pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        check!(initial_size != 0);
        // We need to ensure that initial_size is not equal to power or rehasher.
        // Since these are constants and not dynamic values, this check is redundant in Rust.
        // However, we keep it to match the C behavior.
        check!(initial_size != crate::hash::POWER as usize);
        check!(initial_size != crate::hash::REHASHER as usize);

        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));

        let arr = vec![OpenEntry { key: None, data: None }; initial_size];
        Arc::new(RwLock::new(OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr,
        }))
    }

    fn query(&self, key: &str) -> usize {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key));

        check!(key != crate::hash::EMPTY_KEY.unwrap_or(""));
        let mut h = hash(key) as usize;

        loop {
            logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size, h));
            let entry = &self.arr[h % self.max_size];
            let cur_key = entry.key;
            if cur_key.is_none() || cur_key.as_deref() == Some(key) {
                logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                return h % self.max_size;
            }
            logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {:?}, data = {:?}", entry.key, entry.data));
            h = rehash(h as u32) as usize;
        }
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {} and data = {}.", key, data));
        logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        check!(((self.cur_size as f32) / self.max_size as f32) < LOAD_FACTOR + EPS);

        self.cur_size += 1;

        if ((self.cur_size as f32) / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density is above the load factor. New max size is {}.", self.max_size));

            let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; self.max_size]);

            for h in 0..(self.max_size / 2) {
                if let Some(cur_key) = old_arr[h].key {
                    let index = self.query(cur_key);
                    self.arr[index] = old_arr[h].clone();
                }
            }
        }

        let index = self.query(key);
        check!(self.arr[index].key.is_none());

        logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size));
        self.arr[index] = OpenEntry { key: Some(key), data: Some(data) };
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key));

        let index = self.query(key);
        let cell = &self.arr[index];

        check!(cell.key.is_some());
        logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {:?}.", cell.data));
        cell.data
    }

    pub fn free_open_hash_table(&mut self) {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        // In Rust, memory is automatically managed, so we don't need to manually free the array.
    }
}
