use crate::log::{insert_log, LogType};
use crate::hash::{hash, rehash, compare_keys, EMPTY_KEY};
use crate::check;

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
    pub fn new(initial_size: usize) -> Self {
        insert_log(LogType::OpenHash, 5, format!("Creating a new table with max size = {}.", initial_size));

        check!(initial_size != 0);
        OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: Self::allocate_arr(initial_size),
        }
    }

    fn allocate_arr(size: usize) -> Vec<OpenEntry> {
        insert_log(LogType::OpenHash, 1, format!("Allocating new array for a table with size = {}.", size));

        vec![OpenEntry {
            key: EMPTY_KEY,
            data: None,
        }; size]
    }

    fn query(&self, key: &str) -> &mut OpenEntry {
        insert_log(LogType::OpenHash, 1, format!("Query in an with key = {}.", key));

        check!(key != EMPTY_KEY.unwrap_or(""));
        let mut h = hash(key);
        loop {
            insert_log(LogType::OpenHash, 0, format!("Trying a cell with hash = {}({}).", h % self.max_size as u32, h));
            let entry = &mut self.arr[h % self.max_size];
            let cur_key = entry.key;
            if cur_key == EMPTY_KEY || compare_keys(cur_key.unwrap(), key) == std::cmp::Ordering::Equal {
                insert_log(LogType::OpenHash, 0, "The cell is empty!");
                return entry;
            }
            insert_log(LogType::OpenHash, 0, format!("Collision! Cell: key = {:?}, data = {:?}", entry.key, entry.data));
            h = rehash(h);
        }
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        insert_log(LogType::OpenHash, 4, format!("Trying to insert a key = {}, data = {}.", key, data));

        insert_log(LogType::OpenHash, 4, format!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        check!(((self.cur_size as f32) / self.max_size as f32) < LOAD_FACTOR + EPS);

        self.cur_size += 1;

        if ((self.cur_size as f32) / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            insert_log(LogType::OpenHash, 4, format!("Table's density is above the load factor. New max size is {}.", self.max_size));

            let old_arr = self.arr.clone();
            self.arr = Self::allocate_arr(self.max_size);

            for h in 0..(self.max_size / 2) {
                let cur_key = old_arr[h].key;
                if cur_key != EMPTY_KEY {
                    *self.query(cur_key.unwrap()) = old_arr[h];
                }
            }
        }

        let cell = self.query(key);

        check!(cell.key == EMPTY_KEY);

        insert_log(LogType::OpenHash, 4, format!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size));
        cell.key = Some(key);
        cell.data = Some(data);
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        insert_log(LogType::OpenHash, 2, format!("Looking for a key = {}.", key));

        let cell = self.query(key);

        check!(cell.key != EMPTY_KEY);

        insert_log(LogType::OpenHash, 2, format!("Returning data = {:?}.", cell.data));
        cell.data
    }

    pub fn free_open_hash_table(&mut self) {
        insert_log(LogType::OpenHash, 3, format!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        self.arr.clear();
    }
}
