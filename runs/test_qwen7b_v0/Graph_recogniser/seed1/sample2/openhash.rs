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
        let table = Self {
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
        let index = self.query(&key);
        let entry = &mut self.arr[index];
        if entry.key.is_none() {
            entry.key = Some(key);
            entry.data = Some(data);
            self.cur_size += 1;
        } else if entry.key.as_ref().unwrap() == &key {
            entry.data = Some(data);
        } else {
            self.refill();
            self.insert(key, data);
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let index = self.query(key);
        let entry = &self.arr[index];
        entry.key.as_ref().filter(|&k| k == key).cloned().map(|_| entry.data.clone().unwrap())
    }

    pub fn free_open_hash_table(&mut self) {}
}

fn refill(&mut self) {
    let new_size = self.max_size * 2;
    self.max_size = new_size;
    self.arr.resize(new_size, OpenEntry { key: None, data: None });
}
