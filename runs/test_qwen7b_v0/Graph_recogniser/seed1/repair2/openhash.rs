use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::{hash, compare_keys};
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;
#[derive(Clone)]
pub struct OpenEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
}
impl OpenEntry {
    fn new() -> OpenEntry {
        OpenEntry { key: None, data: None }
    }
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
            arr: vec![OpenEntry::new(); initial_size],
        };
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        let h = hash(key);
        let hh = h % self.max_size;
        hh
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        if ((self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR) {
            self.resize();
        }

        let index = self.query(key);
        if let Some(entry) = self.arr.get_mut(index) {
            if entry.key.is_none() {
                entry.key = Some(key);
                entry.data = Some(data);
                self.cur_size += 1;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        let index = self.query(key);
        if let Some(entry) = self.arr.get(index) {
            if entry.key.as_ref().map_or(false, |k| k == key) {
                return entry.data;
            }
        }

        None
    }

    pub fn free_open_hash_table(&mut self) {
        self.arr.clear();
    }

    fn resize(&mut self) {
        self.max_size *= 2;
        let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry::new(); self.max_size]);
        for entry in old_arr.into_iter() {
            if let Some(key) = entry.key {
                self.insert(key, entry.data.unwrap());
            }
        }
    }
}
