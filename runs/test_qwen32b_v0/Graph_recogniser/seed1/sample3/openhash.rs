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
    logger: Logger,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Self {
        let logger = Logger::new();
        logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));

        check!(initial_size != 0);
        check!(initial_size as u32 != crate::hash::POWER && initial_size as u32 != crate::hash::REHASHER);

        let mut table = Self {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
            logger,
        };

        table
    }

    fn query(&self, key: &str) -> usize {
        self.logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key));

        check!(key != crate::hash::EMPTY_KEY.unwrap());
        let mut h = hash(key);

        loop {
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size as u32, h));
            let index = h % self.max_size as u32;
            let entry = &self.arr[index as usize];
            let cur_key = entry.key;
            if cur_key.is_none() || cur_key.unwrap() == key {
                self.logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                return index as usize;
            }
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {}.", entry.key.unwrap(), entry.data.unwrap()));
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
            self.logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density in above the load factor. New max size is {}.", self.max_size));

            let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; self.max_size]);

            for h in 0..self.max_size / 2 {
                let cur_key = old_arr[h].key;
                if cur_key.is_some() {
                    let index = self.query(cur_key.unwrap());
                    self.arr[index] = old_arr[h].clone();
                }
            }
        }

        let cell = self.query(key);

        check!(self.arr[cell].key.is_none());

        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size));
        self.arr[cell].key = Some(key);
        self.arr[cell].data = Some(data);
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key));

        let cell = self.query(key);

        check!(self.arr[cell].key.is_some());

        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {}.", self.arr[cell].data.unwrap()));
        self.arr[cell].data
    }

    pub fn free_open_hash_table(&mut self) {
        self.logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        self.arr.clear();
    }
}
