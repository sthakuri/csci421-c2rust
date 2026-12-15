use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::{hash, rehash};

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
    logger: Logger,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Self {
        check!(initial_size != 0);
        check!(initial_size != crate::hash::POWER as usize && initial_size != crate::hash::REHASHER as usize);

        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size).into());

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
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size, h).into());
            let entry = &self.arr[h % self.max_size];
            match entry.key {
                Some(cur_key) if cur_key == key => return h % self.max_size,
                None => return h % self.max_size,
                _ => {
                    self.logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {:?}.", entry.key.unwrap_or(""), entry.data).into());
                    h = rehash(h);
                }
            }
        }
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {} and data = {}.", key, data).into());
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());

        check!(((self.cur_size as f32) / self.max_size as f32) < LOAD_FACTOR + EPS);

        self.cur_size += 1;

        if ((self.cur_size as f32) / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            self.logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density in above the load factor. New max size is {}.", self.max_size).into());

            let old_arr = std::mem::take(&mut self.arr);
            self.arr.resize_with(self.max_size, || OpenEntry { key: None, data: None });

            for h in 0..old_arr.len() {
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

    pub fn find(&self, key: &str) -> Option<&'static str> {
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key).into());
        let cell_index = self.query(key);
        let cell = &self.arr[cell_index];
        check!(cell.key.is_some());

        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {:?}.", cell.data).into());
        cell.data
    }

    pub fn free_open_hash_table(&mut self) {
        self.logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
    }
}
