use std::collections::VecDeque;
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;
pub struct CuckooEntry {
    key: Option<String>,
    data: Option<String>,
    marker: u32,
}
pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: VecDeque<CuckooEntry>,
    second_arr: VecDeque<CuckooEntry>,
}
impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = Self {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: VecDeque::with_capacity(initial_size),
            second_arr: VecDeque::with_capacity(initial_size),
        };
        table.allocate_arrays();
        Arc::new(RwLock::new(table))
    }

    fn allocate_arrays(&mut self) {
        debugin!(insert_log!(CUCKOO_HASH_LOG, 1, "Allocating new arrays for a table with size = {}.", self.max_size));

        for _ in 0..self.max_size {
            self.first_arr.push_back(CuckooEntry {
                key: None,
                data: None,
                marker: 0,
            });
            self.second_arr.push_back(CuckooEntry {
                key: None,
                data: None,
                marker: 0,
            });
        }
    }

    pub fn insert(&mut self, key: String, data: String) {
        debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Trying to insert a key = {} and data = {}.", key, data));

        debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        check!(((self.cur_size as f32 / self.max_size as f32) < LOAD_FACTOR + EPS));

        self.cur_size += 1;

        if ((self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR) {
            self.max_size *= 2;
            debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Table's density is above the load factor. New max size is {}.", self.max_size));

            self.recreate(self.max_size);
        }

        if let Some(entry) = self.get_first_entry(&key) {
            if entry.key.is_none() {
                debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Inserting key = {}, data = {}. Current size = {}, maximum size = {}", key, data, self.cur_size, self.max_size));
                entry.key = Some(key);
                entry.data = Some(data);
            } else {
                debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Key collision occurred. Resolving..."));
                self.resolve_collision(&key, &data);
            }
        } else {
            panic!("Failed to get entry");
        }
    }

    fn resolve_collision(&mut self, key: &String, data: &String) {
        let mut key = key.clone();
        let mut data = data.clone();
        let mut attempts = 0;

        loop {
            attempts += 1;
            let first_entry = self.get_first_entry(&key);
            let second_entry = self.get_second_entry(&key);

            self.swap_key_data_entry(&mut key, &mut data, first_entry);
            first_entry.marker = self.cur_marker;

            if second_entry.marker == self.cur_marker {
                debugin!(insert_log!(CUCKOO_HASH_LOG, 5, "A cycle has been detected and the table needs to be recreated."));
                self.refill();
                self.insert(key, data);
                break;
            }

            if let Some(_) = self.try_to_store(&key, &data, second_entry) {
                break;
            }

            self.swap_key_data_entry(&mut key, &mut data, second_entry);
            second_entry.marker = self.cur_marker;

            if first_entry.marker == self.cur_marker {
                debugin!(insert_log!(CUCKOO_HASH_LOG, 5, "A cycle has been detected and the table needs to be recreated."));
                self.refill();
                self.insert(key, data);
                break;
            }

            if let Some(_) = self.try_to_store(&key, &data, first_entry) {
                break;
            }

            if attempts > self.max_size {
                panic!("Maximum attempts exceeded, unable to resolve collision.");
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        debugin!(insert_log!(CUCKOO_HASH_LOG, 2, "Looking for a key = {}.", key));

        if let Some(entry) = self.get_first_entry(key) {
            if let Some(k) = &entry.key {
                if k == key {
                    debugin!(insert_log!(CUCKOO_HASH_LOG, 2, "Returning data = {}.", entry.data.as_ref().unwrap()));
                    return entry.data.clone();
                }
            }
        }

        if let Some(entry) = self.get_second_entry(key) {
            if let Some(k) = &entry.key {
                if k == key {
                    debugin!(insert_log!(CUCKOO_HASH_LOG, 2, "Returning data = {}.", entry.data.as_ref().unwrap()));
                    return entry.data.clone();
                }
            }
        }

        None
    }

    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Resizing the table with new max size = {}.", new_size));

        self.recreate(new_size);
    }

    fn refill(&mut self) {
        let new_size = self.max_size + 1;
        debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Refilling the table with new max size = {}.", new_size));

        self.recreate(new_size);
    }

    fn recreate(&mut self, new_size: u32) {
        debugin!(insert_log!(CUCKOO_HASH_LOG, 4, "Recreating the table with new max size = {}.", new_size));

        check!(new_size > 0);
        check!((new_size as f32 * LOAD_FACTOR + EPS) > self.cur_size as f32);

        let old_first = std::mem::replace(&mut self.first_arr, VecDeque::with_capacity(new_size as usize));
        let old_second = std::mem::replace(&mut self.second_arr, VecDeque::with_capacity(new_size as usize));

        for entry in old_first.iter_mut() {
            if let Some(key) = &entry.key {
                self.insert(key.clone(), entry.data.take().unwrap());
            }
        }

        for entry in old_second.iter_mut() {
            if let Some(key) = &entry.key {
                self.insert(key.clone(), entry.data.take().unwrap());
            }
        }

        drop(old_first);
        drop(old_second);
    }

    fn get_first_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        debugin!(insert_log!(CUCKOO_HASH_LOG, 1, "Looking for key = {} with hash = {}({}) in the first array.", key, hh, h));

        &mut self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        debugin!(insert_log!(CUCKOO_HASH_LOG, 1, "Looking for key = {} with hash = {}({}) in the second array.", key, hh, h));

        &mut self.second_arr[hh as usize]
    }

    fn try_to_store(&mut self, key: &String, data: &String, entry: &mut CuckooEntry) -> bool {
        debugin!(insert_log!(CUCKOO_HASH_LOG, 0, "Trying to store key = {} and data = ...", key));

        if entry.key.is_none() {
            debugin!(insert_log!(CUCKOO_HASH_LOG, 0, "...success."));

            entry.key = Some(key.clone());
            entry.data = Some(data.clone());
            true
        } else {
            debugin!(insert_log!(CUCKOO_HASH_LOG, 0, "...failure."));

            check!(compare_keys(entry.key.as_ref().unwrap(), key) != 0);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut String, data: &mut String, entry: &mut CuckooEntry) {
        debugin!(insert_log!(CUCKOO_HASH_LOG, 2, "Swapping key = {} and data = {} with key = {} and data = {}.",
            key, data, entry.key.as_ref().unwrap(), entry.data.as_ref().unwrap()));

        check!(key != &mut "" && data != &mut "");

        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(key.clone());
        entry.data = Some(data.clone());
        *key = swap_key;
        *data = swap_data;
    }
}
