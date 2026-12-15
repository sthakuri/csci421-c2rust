use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::{hash, rehash, compare_keys, Key, Data};

const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

pub struct OpenEntry {
    key: Option<Key>,
    data: Option<Data>,
}

pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
    logger: Logger,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Self {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size).into());
        check!(initial_size != 0);
        check!(initial_size != crate::hash::POWER as usize && initial_size != crate::hash::REHASHER as usize);

        OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
            logger,
        }
    }

    fn query(&self, key: &str) -> usize {
        self.logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key).into());
        check!(key != crate::hash::EMPTY_KEY.unwrap_or(""));
        let mut h = hash(key);

        loop {
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size as Hash, h).into());
            let index = (h % self.max_size as Hash) as usize;
            let entry = &self.arr[index];
            if entry.key.is_none() || compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
                self.logger.insert_log(LogType::OpenHash, 0, format_args!("The cell is empty!").into());
                return index;
            }
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {}.", entry.key.unwrap(), entry.data.unwrap()).into());
            h = rehash(h);
        }
    }

    pub fn insert(&mut self, key: Key, data: Data) {
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {}, data = {}.", key, data).into());
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        check!((self.cur_size as f32) / (self.max_size as f32) < LOAD_FACTOR + EPS);

        self.cur_size += 1;

        if (self.cur_size as f32) / (self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            self.logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density in above the load factor. New max size is {}.", self.max_size).into());

            let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; self.max_size]);
            for h in 0..(self.max_size / 2) {
                if let Some(cur_key) = old_arr[h].key {
                    let index = self.query(cur_key);
                    self.arr[index] = old_arr[h].clone();
                }
            }
        }

        let cell_index = self.query(key);
        let cell = &mut self.arr[cell_index];

        check!(cell.key.is_none());

        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size).into());
        cell.key = Some(key);
        cell.data = Some(data);
    }

    pub fn find(&self, key: &str) -> Option<Data> {
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key).into());
        let cell = &self.arr[self.query(key)];

        check!(cell.key.is_some());

        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {}.", cell.data.unwrap()).into());
        cell.data
    }

    pub fn free_open_hash_table(&mut self) {
        self.logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        drop(self.arr);
    }
}
