use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;

const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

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
    pub fn new(logger: Arc<Logger>, initial_size: usize) -> Arc<RwLock<Self>> {
        logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));
        check!(initial_size != 0);
        check!(initial_size as u32 != crate::hash::POWER && initial_size as u32 != crate::hash::REHASHER);

        let arr = vec![OpenEntry { key: None, data: None }; initial_size];
        Arc::new(RwLock::new(Self {
            cur_size: 0,
            max_size: initial_size,
            arr,
        }))
    }

    fn query(&self, logger: Arc<Logger>, key: &str) -> usize {
        logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key));
        check!(key != crate::hash::EMPTY_KEY.unwrap_or(""));
        let mut h = hash(key);

        loop {
            logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size, h));
            let entry = &self.arr[h % self.max_size];
            match entry.key {
                Some(cur_key) => {
                    if cur_key == key || cur_key.is_empty() {
                        logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                        return h % self.max_size;
                    } else {
                        logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {:?}.", cur_key, entry.data));
                    }
                },
                None => {
                    logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                    return h % self.max_size;
                }
            }
            h = crate::hash::rehash(h);
        }
    }

    pub fn insert(&mut self, logger: Arc<Logger>, key: &'static str, data: &'static str) {
        logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {} and data = {}.", key, data));
        logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        check!(((self.cur_size as f32) / self.max_size as f32) < LOAD_FACTOR + EPS);

        self.cur_size += 1;

        if ((self.cur_size as f32) / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density in above the load factor. New max size is {}.", self.max_size));

            let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; self.max_size]);

            for h in 0..self.max_size / 2 {
                if let Some(cur_key) = old_arr[h].key {
                    let pos = self.query(logger.clone(), cur_key);
                    self.arr[pos] = old_arr[h].clone();
                }
            }
        }

        let cell_index = self.query(logger.clone(), key);
        let cell = &mut self.arr[cell_index];

        check!(cell.key.is_none());

        logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size));
        cell.key = Some(key);
        cell.data = Some(data);
    }

    pub fn find(&self, logger: Arc<Logger>, key: &str) -> Option<&'static str> {
        logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key));

        let cell_index = self.query(logger.clone(), key);
        let cell = &self.arr[cell_index];

        check!(cell.key.is_some());

        logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {:?}.", cell.data));
        cell.data
    }

    pub fn free_open_hash_table(&mut self, logger: Arc<Logger>) {
        logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        // In Rust, memory is automatically managed, so we don't need to manually free memory.
    }
}
