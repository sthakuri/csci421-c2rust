use std::collections::HashMap;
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
        Arc::new(RwLock::new(OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        }))
    }
    fn query(&self, key: &str) -> usize {
        let hash_value = hash(key);
        hash_value as usize % self.max_size
    }
    pub fn insert(&mut self, key: String, data: String) {
        let key_clone = key.clone();
        let data_clone = data.clone();

        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR + EPS {
            self.resize();
        }

        if self.arr[self.query(&key)].key.is_none() {
            self.arr[self.query(&key)] = OpenEntry { key: Some(key_clone), data: Some(data_clone) };
        } else {
            self.resize();
            self.insert(key_clone, data_clone);
        }

        self.cur_size += 1;
    }
    pub fn find(&self, key: &str) -> Option<&String> {
        self.arr[self.query(key)].key.as_ref().filter(|k| k == key).and_then(|_| self.arr[self.query(key)].data.as_ref())
    }
    pub fn free_open_hash_table(&mut self) {
        self.arr.clear();
    }
    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        let mut old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; new_size]);

        self.max_size = new_size;

        for entry in old_arr {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }
}
