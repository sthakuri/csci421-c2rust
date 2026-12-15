use std::sync::{Arc, RwLock};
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
}
impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
        };
        check!(initial_size >= 2);
        check!(initial_size != super::POWER && initial_size != super::REHASHER);
        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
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
        loop {
            self.swap_key_data_entry(&mut self.key, &mut self.data, first_entry);
            first_entry.marker = self.cur_marker;
            let second_entry = self.get_second_entry(key);
            if second_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }
            if self.try_to_store(key, data, second_entry) {
                break;
            }
            self.swap_key_data_entry(&mut self.key, &mut self.data, second_entry);
            second_entry.marker = self.cur_marker;
            let first_entry = self.get_first_entry(key);
            if first_entry.marker == self.cur_marker {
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
        let first_entry = self.get_first_entry_c(key);
        if first_entry.key.is_some() && first_entry.key.as_ref().unwrap() == key {
            return first_entry.data;
        }
        let second_entry = self.get_second_entry_c(key);
        if second_entry.key.is_some() && second_entry.key.as_ref().unwrap() == key {
            return second_entry.data;
        }
        None
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        let mut old_first = self.first_arr.clone();
        let mut old_second = self.second_arr.clone();

        self.init(new_size as usize);
        for entry in old_first.iter_mut() {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }
        for entry in old_second.iter_mut() {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }
    }

    fn init(&mut self, size: usize) {
        self.cur_size = 0;
        self.cur_marker = 0;
        self.max_size = size as u32;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; size];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; size];
    }

    fn get_first_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &mut self.first_arr[hh as usize]
    }

    fn get_first_entry_c(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &mut self.second_arr[hh as usize]
    }

    fn get_second_entry_c(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.second_arr[hh as usize]
    }

    fn try_to_store(&mut self, key: &'static str, data: &'static str, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else if entry.key.as_ref().unwrap() != key {
            false
        } else {
            true
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut &'static str, data: &mut &'static str, entry: &mut CuckooEntry) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(*key);
        entry.data = Some(*data);
        *key = swap_key;
        *data = swap_data;
    }
}
