use std::collections::VecDeque;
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
    arr: Vec<VecDeque<OpenEntry>>,
}
impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = Self {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![VecDeque::with_capacity(initial_size); initial_size],
        };
        table.allocate_arrays();
        Arc::new(RwLock::new(table))
    }

    fn allocate_arrays(&mut self) {
        debugin!(insert_log!(OPEN_HASH_LOG, 1, "Allocating new arrays for a table with size = {}.", self.max_size));

        for row in self.arr.iter_mut() {
            for _ in 0..self.max_size {
                row.push_back(OpenEntry {
                    key: None,
                    data: None,
                });
            }
        }
    }

    pub fn insert(&mut self, key: String, data: String) {
        debugin!(insert_log!(OPEN_HASH_LOG, 4, "Trying to insert a key = {} and data = {}.", key, data));

        debugin!(insert_log!(OPEN_HASH_LOG, 4, "Current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        check!(((self.cur_size as f32 / self.max_size as f32) < LOAD_FACTOR + EPS));

        self.cur_size += 1;

        if ((self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR) {
            self.max_size *= 2;
            debugin!(insert_log!(OPEN_HASH_LOG, 4, "Table's density is above the load factor. New max size is {}.", self.max_size));

            self.resize();
        }

        let index = hash(&key) as usize % self.max_size;

        for entry in self.arr[index].iter_mut() {
            if entry.key.is_none() {
                debugin!(insert_log!(OPEN_HASH_LOG, 4, "Inserting key = {}, data = {}. Current size = {}, maximum size = {}", key, data, self.cur_size, self.max_size));
                entry.key = Some(key.clone());
                entry.data = Some(data.clone());
                return;
            }
        }

        panic!("No empty slot found for insertion.");
    }

    pub fn find(&self, key: &str) -> Option<String> {
        debugin!(insert_log!(OPEN_HASH_LOG, 2, "Looking for a key = {}.", key));

        let index = hash(key) as usize % self.max_size;

        for entry in self.arr[index].iter() {
            if let Some(k) = &entry.key {
                if k == key {
                    debugin!(insert_log!(OPEN_HASH_LOG, 2, "Returning data = {}.", entry.data.as_ref().unwrap()));
                    return entry.data.clone();
                }
            }
        }

        None
    }

    pub fn free_open_hash_table(self) {
        debugin!(insert_log!(OPEN_HASH_LOG, 3, "Deleting a table with current size = {} and maximum size = {}.", self.cur_size, self.max_size));
    }

    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        debugin!(insert_log!(OPEN_HASH_LOG, 4, "Resizing the table with new max size = {}.", new_size));

        self.recreate(new_size);
    }

    fn recreate(&mut self, new_size: usize) {
        debugin!(insert_log!(OPEN_HASH_LOG, 4, "Recreating the table with new max size = {}.", new_size));

        check!(new_size > 0);
        check!((new_size as f32 * LOAD_FACTOR + EPS) > self.cur_size as f32);

        let old_arr = std::mem::take(&mut self.arr);

        for row in old_arr.iter() {
            for entry in row.iter() {
                if let Some(key) = &entry.key {
                    self.insert(key.clone(), entry.data.take().unwrap());
                }
            }
        }

        drop(old_arr);
    }
}
