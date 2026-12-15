use std::sync::{Arc, RwLock};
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
}
impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        };
        check!(initial_size != 0);
        check!(initial_size != super::POWER && initial_size != super::REHASHER);
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        let h = hash(key);
        let hh = h % self.max_size as u32;
        hh as usize
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
            self.resize();
        }
        self.cur_size += 1;
        let cell = self.query(key);
        check!(self.arr[cell].key.is_none());
        self.arr[cell].key = Some(key);
        self.arr[cell].data = Some(data);
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        let cell = self.query(key);
        if self.arr[cell].key.is_some() && self.arr[cell].key.as_ref().unwrap() == key {
            self.arr[cell].data
        } else {
            None
        }
    }

    pub fn free_open_hash_table(&mut self) {
        self.arr.clear();
    }

    fn resize(&mut self) {
        self.max_size *= 2;
        let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; self.max_size]);
        for entry in old_arr {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }
    }
}
