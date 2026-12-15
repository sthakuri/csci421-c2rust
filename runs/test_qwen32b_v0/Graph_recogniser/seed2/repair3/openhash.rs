use crate::hash::{hash, Key};
use crate::log::{insert_log, LogType};
use crate::check;
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Debug, Clone)]
struct OpenEntry {
    key: Option<Key>,
    data: Option<Key>,
}

#[derive(Debug)]
pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Self {
        insert_log(LogType::OpenHash, 5, format!("Creating a new table with max size = {}.", initial_size).to_string());
        check!(initial_size != 0);
        Self {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        }
    }

    fn query(&self, key: &str) -> usize {
        insert_log(LogType::OpenHash, 1, format!("Query in an with key = {}.", key).to_string());
        check!(key != crate::hash::EMPTY_KEY.unwrap());
        let mut h = hash(key);
        loop {
            insert_log(LogType::OpenHash, 0, format!("Trying a cell with hash = {}({}).", h % self.max_size as u32, h).to_string());
            let entry = &self.arr[(h % self.max_size as u32) as usize];
            if entry.key.is_none() || crate::hash::compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
                insert_log(LogType::OpenHash, 0, "The cell is empty!".to_string());
                return (h % self.max_size as u32) as usize;
            }
            insert_log(LogType::OpenHash, 0, format!("Collision! Cell: key = {:?}, data = {:?}", entry.key, entry.data).to_string());
            h = crate::hash::rehash(h);
        }
    }

    pub fn insert(&mut self, key: Key, data: Key) {
        insert_log(LogType::OpenHash, 4, format!("Trying to insert a key = {}, data = {}.", key, data).to_string());
        insert_log(LogType::OpenHash, 4, format!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size).to_string());
        check!(((self.cur_size as f32) / (self.max_size as f32)) < LOAD_FACTOR + EPS);

        self.cur_size += 1;
        if ((self.cur_size as f32) / (self.max_size as f32)) > LOAD_FACTOR {
            self.max_size *= 2;
            insert_log(LogType::OpenHash, 4, format!("Table's density in above the load factor. New max size is {}.", self.max_size).to_string());

            let old_arr = self.arr.clone();
            self.arr = vec![OpenEntry { key: None, data: None }; self.max_size];

            for h in 0..(self.max_size / 2) {
                let cur_key = &old_arr[h].key;
                if cur_key.is_some() {
                    let pos = self.query(cur_key.unwrap());
                    self.arr[pos] = old_arr[h].clone();
                }
            }
        }

        let cell_pos = self.query(key);
        let cell = &mut self.arr[cell_pos];

        check!(cell.key.is_none());

        insert_log(LogType::OpenHash, 4, format!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size).to_string());
        cell.key = Some(key);
        cell.data = Some(data);
    }

    pub fn find(&self, key: &str) -> Option<Key> {
        insert_log(LogType::OpenHash, 2, format!("Looking for a key = {}.", key).to_string());
        let cell_pos = self.query(key);
        let cell = &self.arr[cell_pos];

        check!(cell.key.is_some());

        insert_log(LogType::OpenHash, 2, format!("Returning data = {}.", cell.data.unwrap()).to_string());
        cell.data
    }

    pub fn free_open_hash_table(&mut self) {
        insert_log(LogType::OpenHash, 3, format!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).to_string());
        self.arr.clear();
    }
}
