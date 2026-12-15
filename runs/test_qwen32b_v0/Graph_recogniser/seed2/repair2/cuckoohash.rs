use crate::hash::{hash, Key};
use crate::log::{insert_log, LogType};
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Debug, Clone)]
struct CuckooEntry {
    key: Option<Key>,
    data: Option<Key>,
    marker: u32,
}

#[derive(Debug)]
pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
}

impl CuckooHashTable {
    pub fn new(initial_size: u32) -> Self {
        insert_log(LogType::CuckooHash, 5, format!("Creating a new table with max size = {}.", initial_size).to_string());
        check!(initial_size >= 2);
        let mut table = Self {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size / 2,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; (initial_size / 2) as usize],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; (initial_size / 2) as usize],
        };
        table
    }

    pub fn insert(&mut self, key: Key, data: Key) {
        insert_log(LogType::CuckooHash, 4, format!("Inserting key = {}, data = {}.", key, data).to_string());
        self.cur_marker += 1;
        if (1. + self.cur_size as f32) > (self.max_size as f32 * LOAD_FACTOR) {
            self.resize();
        }
        self.cur_size += 1;

        let mut first_entry = self.get_first_entry_mut(key);
        if self.try_to_store(key, data, &mut first_entry) {
            return;
        }

        let mut second_entry = self.get_second_entry_mut(key);
        if self.try_to_store(key, data, &mut second_entry) {
            return;
        }

        loop {
            self.swap_key_data_entry(&mut first_entry.key, &mut first_entry.data, &mut first_entry);
            first_entry.marker = self.cur_marker;

            second_entry = self.get_second_entry_mut(key);
            if second_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, &mut second_entry) {
                break;
            }

            self.swap_key_data_entry(&mut second_entry.key, &mut second_entry.data, &mut second_entry);
            second_entry.marker = self.cur_marker;

            first_entry = self.get_first_entry_mut(key);
            if first_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, &mut first_entry) {
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<Key> {
        insert_log(LogType::CuckooHash, 3, format!("Looking for key = {}.", key).to_string());
        let entry = self.get_first_entry(key);
        if entry.key.is_some() && crate::hash::compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
            insert_log(LogType::CuckooHash, 2, format!("The key is found in the first array. Returning data = {}.", entry.data.unwrap()).to_string());
            return entry.data;
        }

        insert_log(LogType::CuckooHash, 2, "The key is not found in the first array.".to_string());
        let entry = self.get_second_entry(key);
        check!(entry.key.is_some() && crate::hash::compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal);

        insert_log(LogType::CuckooHash, 2, format!("The key is found in the second array. Returning data = {}.", entry.data.unwrap()).to_string());
        entry.data
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        insert_log(LogType::CuckooHash, 4, format!("Recreating the table with new max size = {}.", new_size * 2).to_string());
        check!(new_size > 0);
        check!((new_size as f32 * LOAD_FACTOR + EPS) > self.cur_size as f32);

        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        let old_size = self.max_size;

        *self = Self::new(new_size);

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

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h).to_string());
        &self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h).to_string());
        &self.second_arr[hh as usize]
    }

    fn get_first_entry_mut(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h).to_string());
        &mut self.first_arr[hh as usize]
    }

    fn get_second_entry_mut(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h).to_string());
        &mut self.second_arr[hh as usize]
    }

    fn try_to_store(&mut self, key: Key, data: Key, entry: &mut CuckooEntry) -> bool {
        insert_log(LogType::CuckooHash, 0, format!("Trying to store key = {}, data = {} ...", key, data).to_string());
        if entry.key.is_none() {
            insert_log(LogType::CuckooHash, 0, "...success.".to_string());
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            insert_log(LogType::CuckooHash, 0, "...failure.".to_string());
            check!(crate::hash::compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut Option<Key>, data: &mut Option<Key>, entry: &mut CuckooEntry) {
        insert_log(LogType::CuckooHash, 2, format!("Swapping key = {:?}, data = {:?} with key = {:?}, data = {:?}.", key, data, entry.key, entry.data).to_string());
        let swap_key = entry.key;
        let swap_data = entry.data;
        entry.key = *key;
        entry.data = *data;
        *key = swap_key;
        *data = swap_data;
    }
}
