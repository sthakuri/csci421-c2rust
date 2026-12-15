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
    arr: HashMap<Hash, OpenEntry>,
}
impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: HashMap::new(),
        };
        let table_ref = Arc::new(RwLock::new(table));
        if (initial_size as f32) * LOAD_FACTOR + EPS > 0.0 {
            let mut table = table_ref.write().unwrap();
            table.resize();
        }
        table_ref
    }
    fn query(&self, key: &str) -> Hash {
        hash(key) % self.max_size as u32
    }
    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        let hash_value = hash(key);
        let hh = hash_value % self.max_size as u32;
        let entry = OpenEntry {
            key: Some(key.to_string()),
            data: Some(data.to_string()),
        };
        if self.arr.insert(hh, entry).is_none() {
            return;
        }
        self.cur_size += 1;
        self.resize();
    }
    pub fn find(&self, key: &str) -> Option<&'static str> {
        if let Some(entry) = self.arr.get(&self.query(key)) {
            if entry.key.as_deref() == Some(key) {
                return entry.data.as_deref();
            }
        }
        None
    }
    pub fn free_open_hash_table(self) {
        drop(self);
    }
    fn resize(&mut self) {
        let old_max_size = self.max_size;
        self.max_size *= 2;
        let old_arr = std::mem::take(&mut self.arr);
        for (_, entry) in old_arr.into_iter() {
            if let Some(key) = entry.key {
                let hh = hash(&key) % self.max_size as u32;
                self.arr.insert(hh, entry);
            }
        }
    }
}
