use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

pub struct CuckooEntry {
    key: Option<&'static str>,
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
        check!(initial_size >= 2);
        check!(initial_size != crate::hash::POWER as usize && initial_size != crate::hash::ALTERNATIVE_POWER as usize);

        let logger = Logger::new();
        logger.insert_log(LogType::CuckooHash, 5, format_args!("Creating a new table with max size = {}.", initial_size).into());

        CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: (initial_size / 2) as u32,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size / 2],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size / 2],
            logger,
        }
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Inserting key = {}, data = {}.", key, data).into());
        self.cur_marker += 1;
        self.logger.insert_log(LogType::CuckooHash, 3, format_args!("Table size = {}, max size = {} and the new marker = {}.", self.cur_size, self.max_size, self.cur_marker).into());

        if 1. + self.cur_size as f32 > self.max_size as f32 * LOAD_FACTOR {
            self.logger.insert_log(LogType::CuckooHash, 4, "Table fillness is above the load factor and it needs to be resized.".into());
            self.resize();
            self.logger.insert_log(LogType::CuckooHash, 2, format_args!("Finished with resizing, continuing with key = {}, data = {}.", key, data).into());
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
                self.logger.insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.".into());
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
                self.logger.insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.".into());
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
        self.logger.insert_log(LogType::CuckooHash, 3, format_args!("Looking for key = {}.", key).into());
        let entry = self.get_first_entry_c(key);
        if let Some(entry_key) = entry.key {
            if entry_key == key {
                self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the first array. Returning data = {:?}.", entry.data).into());
                return entry.data;
            }
        }

        self.logger.insert_log(LogType::CuckooHash, 2, "The key is not found in the first array.".into());
        let entry = self.get_second_entry_c(key);
        check!(entry.key.is_some() && entry.key.unwrap() == key);

        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the second array. Returning data = {:?}.", entry.data).into());
        entry.data
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Recreating the table with new max size = {}.", new_size * 2).into());
        check!(new_size > 0);
        check!((new_size as f32) * LOAD_FACTOR + EPS > self.cur_size as f32);

        let old_first = std::mem::take(&mut self.first_arr);
        let old_second = std::mem::take(&mut self.second_arr);
        let old_size = self.max_size;

        self.max_size = new_size;
        self.first_arr.resize_with(new_size as usize, || CuckooEntry { key: None, data: None, marker: 0 });
        self.second_arr.resize_with(new_size as usize, || CuckooEntry { key: None, data: None, marker: 0 });

        for i in 0..old_size {
            if let Some(entry_key) = old_first[i as usize].key {
                self.insert(entry_key, old_first[i as usize].data.unwrap());
            }
        }

        for i in 0..old_size {
            if let Some(entry_key) = old_second[i as usize].key {
                self.insert(entry_key, old_second[i as usize].data.unwrap());
            }
        }
    }

    fn get_first_entry(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h).into());

        let ret = &mut self.first_arr[hh as usize];
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {:?}, marker = {}.", ret.key.unwrap_or(""), ret.data, ret.marker).into());

        ret
    }

    fn get_first_entry_c(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h).into());

        let ret = &self.first_arr[hh as usize];
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {:?}, marker = {}.", ret.key.unwrap_or(""), ret.data, ret.marker).into());

        ret
    }

    fn get_second_entry(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h).into());

        let ret = &mut self.second_arr[hh as usize];
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {:?}, marker = {}.", ret.key.unwrap_or(""), ret.data, ret.marker).into());

        ret
    }

    fn get_second_entry_c(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h).into());

        let ret = &self.second_arr[hh as usize];
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {:?}, marker = {}.", ret.key.unwrap_or(""), ret.data, ret.marker).into());

        ret
    }

    fn try_to_store(&mut self, key: &'static str, data: &'static str, entry: &mut CuckooEntry) -> bool {
        self.logger.insert_log(LogType::CuckooHash, 0, format_args!("Trying to store key = {}, data = {} ...", key, data).into());

        if entry.key.is_none() {
            self.logger.insert_log(LogType::CuckooHash, 0, "...success.".into());

            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            self.logger.insert_log(LogType::CuckooHash, 0, "...failure.".into());
            check!(crate::hash::compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut &'static str, data: &mut &'static str, entry: &mut CuckooEntry) {
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("Swapping key = {}, data = {} with key = {}, data = {:?}.", *key, *data, entry.key.unwrap_or(""), entry.data).into());

        let swap_key = entry.key.unwrap();
        let swap_data = entry.data.unwrap();
        entry.key = Some(*key);
        entry.data = Some(*data);
        *key = swap_key;
        *data = swap_data;
    }

    pub fn free_cukoo_hash_table(&mut self) {
        self.logger.insert_log(LogType::CuckooHash, 5, format_args!("Deleting hash table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
    }
}
