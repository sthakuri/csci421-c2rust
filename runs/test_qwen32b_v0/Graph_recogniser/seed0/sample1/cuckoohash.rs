use crate::log::{insert_log, LogType};
use crate::hash::{hash, compare_keys, EMPTY_KEY};
use crate::check;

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
    pub fn new(initial_size: usize) -> Self {
        insert_log(LogType::CuckooHash, 5, format!("Creating a new table with max size = {}.", initial_size));

        check!(initial_size >= 2);
        let max_size = (initial_size / 2) as u32;
        CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size,
            first_arr: Self::allocate_arr(max_size),
            second_arr: Self::allocate_arr(max_size),
        }
    }

    fn allocate_arr(size: u32) -> Vec<CuckooEntry> {
        insert_log(LogType::CuckooHash, 1, format!("Allocating new array with size = {}.", size));

        vec![CuckooEntry {
            key: EMPTY_KEY,
            data: None,
            marker: 0,
        }; size as usize]
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        insert_log(LogType::CuckooHash, 4, format!("Inserting key = {}, data = {}.", key, data));

        self.cur_marker += 1;
        if (1.0 + self.cur_size as f32) > (self.max_size as f32 * LOAD_FACTOR) {
            insert_log(LogType::CuckooHash, 4, "Table fillness is above the load factor and it needs to be resized.");
            self.resize();
            insert_log(LogType::CuckooHash, 2, format!("Finished with resizing, continuing with key = {}, data = {}.", key, data));
        }

        self.cur_size += 1;
        let mut first_entry = self.get_first_entry(key);
        if self.try_to_store(key, data, &mut first_entry) {
            return;
        }

        let mut second_entry = self.get_second_entry(key);
        if self.try_to_store(key, data, &mut second_entry) {
            return;
        }

        loop {
            self.swap_key_data_entry(&mut first_entry.key, &mut first_entry.data, &mut first_entry);
            first_entry.marker = self.cur_marker;

            second_entry = self.get_second_entry(key);
            if second_entry.marker == self.cur_marker {
                insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.");
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, &mut second_entry) {
                break;
            }

            self.swap_key_data_entry(&mut second_entry.key, &mut second_entry.data, &mut second_entry);
            second_entry.marker = self.cur_marker;

            first_entry = self.get_first_entry(key);
            if first_entry.marker == self.cur_marker {
                insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.");
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, &mut first_entry) {
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        insert_log(LogType::CuckooHash, 3, format!("Looking for key = {}.", key));

        let entry = self.get_first_entry(key);
        if entry.key.is_some() && compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
            insert_log(LogType::CuckooHash, 2, format!("The key is found in the first array. Returning data = {:?}.", entry.data));
            return entry.data;
        }

        insert_log(LogType::CuckooHash, 2, "The key is not found in the first array.");
        let entry = self.get_second_entry(key);
        check!(entry.key.is_some() && compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal);

        insert_log(LogType::CuckooHash, 2, format!("The key is found in the second array. Returning data = {:?}.", entry.data));
        entry.data
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        insert_log(LogType::CuckooHash, 4, format!("Recreating the table with new max size = {}.", new_size * 2));

        check!(new_size > 0);
        check!((new_size as f32 * LOAD_FACTOR + EPS) > self.cur_size as f32);

        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        let old_size = self.max_size;

        self.cur_size = 0;
        self.max_size = new_size;
        self.first_arr = Self::allocate_arr(new_size);
        self.second_arr = Self::allocate_arr(new_size);

        for i in 0..old_size {
            let cur_entry = &old_first[i as usize];
            if cur_entry.key != EMPTY_KEY {
                self.insert(cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }

        for i in 0..old_size {
            let cur_entry = &old_second[i as usize];
            if cur_entry.key != EMPTY_KEY {
                self.insert(cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h));

        let ret = &self.first_arr[hh as usize];
        insert_log(LogType::CuckooHash, 1, format!("Found key = {:?}, data = {:?}, marker = {}.", ret.key, ret.data, ret.marker));

        ret
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h));

        let ret = &self.second_arr[hh as usize];
        insert_log(LogType::CuckooHash, 1, format!("Found key = {:?}, data = {:?}, marker = {}.", ret.key, ret.data, ret.marker));

        ret
    }

    fn try_to_store(&mut self, key: &'static str, data: &'static str, entry: &mut CuckooEntry) -> bool {
        insert_log(LogType::CuckooHash, 0, format!("Trying to store key = {}, data = {} ...", key, data));

        if entry.key == EMPTY_KEY {
            insert_log(LogType::CuckooHash, 0, "...success.");

            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            insert_log(LogType::CuckooHash, 0, "...failure.");

            check!(compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut Option<&'static str>, data: &mut Option<&'static str>, entry: &mut CuckooEntry) {
        insert_log(LogType::CuckooHash, 2, format!("Swapping key = {:?}, data = {:?} with key = {:?}, data = {:?}.", *key, *data, entry.key, entry.data));

        check!(key.is_some() && data.is_some() && entry.key.is_some());

        let swap_key = entry.key.unwrap();
        let swap_data = entry.data.unwrap();
        entry.key = *key;
        entry.data = *data;
        *key = Some(swap_key);
        *data = Some(swap_data);
    }
}
