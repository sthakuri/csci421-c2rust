use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::{hash, Key};
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

pub struct CuckooEntry {
    key: Option<Key>,
    data: Option<&'static str>,
    marker: u32,
}

pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
    logger: Logger,
}

impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Self {
        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));

        check!(initial_size >= 2);
        check!(initial_size as u32 != crate::hash::POWER && initial_size as u32 != crate::hash::ALTERNATIVE_POWER);

        let mut table = Self {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: Vec::new(),
            second_arr: Vec::new(),
            logger,
        };

        table.initialize_table();
        table
    }

    pub fn insert(&mut self, key: Key, data: &'static str) {
        self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Inserting key = {}, data = {}.", key, data));
        self.cur_marker += 1;
        if 1.0 + self.cur_size as f32 > self.max_size as f32 * LOAD_FACTOR {
            self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Table fillness is above the load factor and it needs to be resized."));
            self.resize();
        }

        self.cur_size += 1;

        let first_entry = self.get_first_entry(key);
        if self.try_to_store(key, data, first_entry) {
            return;
        }

        let second_entry = self.get_second_entry(key);
        if self.try_to_store(key, data, second_entry) {
            return;
        }

        let mut key = key;
        let mut data = data;

        loop {
            self.swap_key_data_entry(&mut key, &mut data, first_entry);
            first_entry.marker = self.cur_marker;

            let second_entry = self.get_second_entry(key);
            if second_entry.marker == self.cur_marker {
                self.logger.insert_log(LogType::CuckooHash, 5, format_args!("A cycle has been detected and the table needs to be recreated."));
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, second_entry) {
                break;
            }

            self.swap_key_data_entry(&mut key, &mut data, second_entry);
            second_entry.marker = self.cur_marker;

            let first_entry = self.get_first_entry(key);
            if first_entry.marker == self.cur_marker {
                self.logger.insert_log(LogType::CuckooHash, 5, format_args!("A cycle has been detected and the table needs to be recreated."));
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, first_entry) {
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        self.logger.insert_log(LogType::CuckooHash, 3, format_args!("Looking for key = {}.", key));

        let first_entry = self.get_first_entry(key);
        if first_entry.key.is_some() && first_entry.key.unwrap() == key {
            self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the first array. Returning data = {}.", first_entry.data.unwrap()));
            return first_entry.data;
        }

        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is not found in the first array."));
        let second_entry = self.get_second_entry(key);
        check!(second_entry.key.is_some() && second_entry.key.unwrap() == key);

        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the second array. Returning data = {}.", second_entry.data.unwrap()));
        second_entry.data
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Recreating the table with new max size = {}.", new_size * 2));

        check!(new_size > 0);
        check!((new_size as f32 * LOAD_FACTOR + EPS) > self.cur_size as f32);

        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        let old_size = self.max_size;

        self.max_size = new_size;
        self.initialize_table();

        for i in 0..old_size {
            let cur_entry = &old_first[i as usize];
            if cur_entry.key.is_some() {
                self.insert(cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }

        for i in 0..old_size {
            let cur_entry = &old_second[i as usize];
            if cur_entry.key.is_some() {
                self.insert(cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h));

        let ret = &mut self.first_arr[hh as usize];
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {}, marker = {}.", ret.key.unwrap_or("empty"), ret.data.unwrap_or("empty"), ret.marker));

        ret
    }

    fn get_second_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h));

        let ret = &mut self.second_arr[hh as usize];
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {}, marker = {}.", ret.key.unwrap_or("empty"), ret.data.unwrap_or("empty"), ret.marker));

        ret
    }

    fn try_to_store(&mut self, key: Key, data: &'static str, entry: &mut CuckooEntry) -> bool {
        self.logger.insert_log(LogType::CuckooHash, 0, format_args!("Trying to store key = {}, data = {} ...", key, data));

        if entry.key.is_none() {
            self.logger.insert_log(LogType::CuckooHash, 0, format_args!("...success."));

            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            self.logger.insert_log(LogType::CuckooHash, 0, format_args!("...failure."));

            check!(entry.key.unwrap() != key);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut Key, data: &mut &'static str, entry: &mut CuckooEntry) {
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("Swapping key = {}, data = {} with key = {}, data = {}.", *key, *data, entry.key.unwrap_or("empty"), entry.data.unwrap_or("empty")));

        check!(key.is_some() && data.is_some() && entry.key.is_some());

        let swap_key = entry.key.unwrap();
        let swap_data = entry.data.unwrap();
        entry.key = Some(*key);
        entry.data = Some(*data);
        *key = swap_key;
        *data = swap_data;
    }

    fn initialize_table(&mut self) {
        self.cur_size = 0;
        self.cur_marker = 0;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; self.max_size as usize];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; self.max_size as usize];
    }
}
