use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;
pub struct OpenEntry {
    key: Option<String>,
    data: Option<String>,
}
pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
}
impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        };
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        let h = hash(key);
        let hh = h % self.max_size as u32;
        hh as usize
    }

    pub fn insert(&mut self, key: String, data: String) {
        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR {
            self.resize();
        }
        self.cur_size += 1;
        let index = self.query(&key);
        if self.arr[index].key.is_none() || self.arr[index].key.as_ref().unwrap() != &key {
            self.arr[index].key = Some(key.clone());
            self.arr[index].data = Some(data);
        } else {
            loop {
                let entry = &mut self.arr[index];
                self.swap_key_data_entry(&mut key, &mut data, entry);
                let new_index = self.query(&key);
                if new_index == index {
                    self.refill();
                    break;
                }
                if self.arr[new_index].key.is_none() || self.arr[new_index].key.as_ref().unwrap() != &key {
                    self.arr[new_index].key = Some(key.clone());
                    self.arr[new_index].data = Some(data);
                    break;
                }
                self.swap_key_data_entry(&mut key, &mut data, &mut self.arr[new_index]);
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let index = self.query(key);
        if self.arr[index].key.is_some() && self.arr[index].key.as_ref().unwrap() == key {
            return self.arr[index].data.clone();
        }
        None
    }

    pub fn free_open_hash_table(self) {
        drop(self);
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: usize) {
        let old_arr = std::mem::take(&mut self.arr);
        self.max_size = new_size;
        self.arr = vec![OpenEntry { key: None, data: None }; new_size];

        for entry in old_arr {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }

    fn swap_key_data_entry(
        &mut self,
        key: &mut String,
        data: &mut String,
        entry: &mut OpenEntry,
    ) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(key.take());
        entry.data = Some(data.take());
        *key = swap_key;
        *data = swap_data;
    }
}
