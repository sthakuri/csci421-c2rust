use crate::hash::{hash, Key, Data, POWER, ALTERNATIVE_POWER};
use crate::log::{LogType, Logger};
use crate::check;
use std::sync::{Arc, RwLock};

const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Clone)]
pub struct CuckooEntry {
    key: Option<Key>,
    data: Option<Data>,
    marker: u32,
}

pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
    logger: Arc<Logger>,
}

impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let logger = Logger::new();
        let max_size = (initial_size as f32 / LOAD_FACTOR) as u32;
        let mut table = CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; max_size as usize],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; max_size as usize],
            logger: logger.clone(),
        };
        table.logger.insert_log(LogType::CuckooHash, 5, format_args!("Creating a new table with max size = {}.", max_size).into());
        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: Key, data: Data) {
        self.cur_marker += 1;
        self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Inserting key = {}, data = {}.", key, data).into());
        if (self.cur_size as f32 + 1.0) > (self.max_size as f32 * LOAD_FACTOR) {
            self.resize();
        }
        self.cur_size += 1;
        let first_index = self.get_index(key, &self.first_arr);
        let mut first_entry = self.first_arr[first_index].clone();
        if self.try_to_store(key, data, &mut first_entry) {
            self.first_arr[first_index] = first_entry;
            return;
        }
        let second_index = self.get_index(key, &self.second_arr);
        let mut second_entry = self.second_arr[second_index].clone();
        if self.try_to_store(key, data, &mut second_entry) {
            self.second_arr[second_index] = second_entry;
            return;
        }
        loop {
            let mut key_swap = first_entry.key.unwrap_or("");
            let mut data_swap = first_entry.data.unwrap_or("");
            self.swap_key_data_entry(&mut key_swap, &mut data_swap, &mut first_entry);
            first_entry.marker = self.cur_marker;
            self.first_arr[first_index] = first_entry.clone();

            let second_index = self.get_index(key, &self.second_arr);
            let mut second_entry = self.second_arr[second_index].clone();
            if second_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }
            if self.try_to_store(key, data, &mut second_entry) {
                self.second_arr[second_index] = second_entry;
                break;
            }

            let mut key_swap = second_entry.key.unwrap_or("");
            let mut data_swap = second_entry.data.unwrap_or("");
            self.swap_key_data_entry(&mut key_swap, &mut data_swap, &mut second_entry);
            second_entry.marker = self.cur_marker;
            self.second_arr[second_index] = second_entry.clone();

            let first_index = self.get_index(key, &self.first_arr);
            let mut first_entry = self.first_arr[first_index].clone();
            if first_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }
            if self.try_to_store(key, data, &mut first_entry) {
                self.first_arr[first_index] = first_entry;
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<Data> {
        let first_index = self.get_index(key, &self.first_arr);
        let entry = &self.first_arr[first_index];
        if let Some(k) = entry.key {
            if k == key {
                self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the first array. Returning data = {}.", entry.data.unwrap()).into());
                return entry.data;
            }
        }
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is not found in the first array.").into());
        let second_index = self.get_index(key, &self.second_arr);
        let entry = &self.second_arr[second_index];
        check!(entry.key.is_some() && entry.key.unwrap() == key);
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the second array. Returning data = {}.", entry.data.unwrap()).into());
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
        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        let old_size = self.max_size;
        self.max_size = new_size;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.cur_size = 0;
        for entry in old_first {
            if let Some(k) = entry.key {
                self.insert(k, entry.data.unwrap());
            }
        }
        for entry in old_second {
            if let Some(k) = entry.key {
                self.insert(k, entry.data.unwrap());
            }
        }
    }

    fn get_index(&self, key: &str, arr: &Vec<CuckooEntry>) -> usize {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the array.", key, hh, h).into());
        hh as usize
    }

    fn try_to_store(&mut self, key: Key, data: Data, entry: &mut CuckooEntry) -> bool {
        self.logger.insert_log(LogType::CuckooHash, 0, format_args!("Trying to store key = {}, data = {} ...", key, data).into());
        if entry.key.is_none() {
            self.logger.insert_log(LogType::CuckooHash, 0, format_args!("...success.").into());
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            self.logger.insert_log(LogType::CuckooHash, 0, format_args!("...failure.").into());
            check!(entry.key.unwrap() != key);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut Key, data: &mut Data, entry: &mut CuckooEntry) {
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("Swapping key = {:?}, data = {:?} with key = {:?}, data = {:?}.", key, data, entry.key, entry.data).into());
        std::mem::swap(key, &mut entry.key);
        std::mem::swap(data, &mut entry.data);
    }

    pub fn free_cuckoo_hash_table(&mut self) {
        self.logger.insert_log(LogType::CuckooHash, 5, format_args!("Deleting hash table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        self.first_arr.clear();
        self.second_arr.clear();
    }
}
