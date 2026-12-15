Let's start by implementing the `hash.rs` file, as it contains some basic functions that will be used throughout the rest of the project.

### FILE: src/hash.rs
```rust
pub type Hash = u32;
pub type Key = &'static str;
pub const EMPTY_KEY: Option<Key> = None;
pub type Data = &'static str;
pub const EMPTY_DATA: Option<Data> = None;
pub const POWER: Hash = 131;
pub const ALTERNATIVE_POWER: Hash = 171;
pub const REHASHER: Hash = 718841;

/// Computes a hash using the given power value.
pub fn hash_by_power(key: Key, power: Hash) -> Hash {
    let mut res: Hash = 0;
    for c in key.chars() {
        res = res * power + c as Hash;
    }
    res
}

/// Computes the default hash using `POWER`.
pub fn hash(key: Key) -> Hash {
    hash_by_power(key, POWER)
}

/// Computes an alternative hash using `ALTERNATIVE_POWER`.
pub fn alternative_hash(key: Key) -> Hash {
    hash_by_power(key, ALTERNATIVE_POWER)
}

/// Compares two keys lexicographically.
pub fn compare_keys(k1: Key, k2: Key) -> std::cmp::Ordering {
    k1.cmp(k2)
}

/// Rehashes an existing hash value.
pub fn rehash(h: Hash) -> Hash {
    h + REHASHER
}
```

Next, we'll implement the `log.rs` file, which handles logging functionality.

### FILE: src/log.rs
```rust
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::fmt;
use crate::check;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogType {
    Log = 0,
    UnitTest = 1,
    OpenHash = 2,
    CuckooHash = 3,
}

pub struct LogInfo {
    priority: u8,
    prefix: &'static str,
    suffix: &'static str,
}

pub struct Logger {
    log_info_table: RwLock<HashMap<LogType, LogInfo>>,
}

impl Logger {
    pub fn new() -> Arc<Self> {
        let mut log_info_table = HashMap::new();
        log_info_table.insert(LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" });
        log_info_table.insert(LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" });
        log_info_table.insert(LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" });
        log_info_table.insert(LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" });

        Arc::new(Logger { log_info_table: RwLock::new(log_info_table) })
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        if let Some(log_info) = self.log_info_table.read().unwrap().get(&log_type) {
            if log_info.priority <= priority {
                print!("{}{}{}", log_info.prefix, format, log_info.suffix);
            }
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut log_info_table = self.log_info_table.write().unwrap();
        let old_priority = log_info_table.get(&log_type).unwrap().priority;
        if let Some(log_info) = log_info_table.get_mut(&log_type) {
            log_info.priority = new_priority;
        }
        old_priority
    }
}
```

Now, we will implement the `openhash.rs` file, which handles operations for the open hash table.

### FILE: src/openhash.rs
```rust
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
    pub fn new(logger: Arc<Logger>, initial_size: usize) -> Arc<RwLock<Self>> {
        logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));
        check!(initial_size != 0);
        check!(initial_size as u32 != crate::hash::POWER && initial_size as u32 != crate::hash::REHASHER);

        let arr = vec![OpenEntry { key: None, data: None }; initial_size];
        Arc::new(RwLock::new(Self {
            cur_size: 0,
            max_size: initial_size,
            arr,
        }))
    }

    fn query(&self, logger: Arc<Logger>, key: &str) -> usize {
        logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key));
        check!(key != crate::hash::EMPTY_KEY.unwrap_or(""));
        let mut h = hash(key);

        loop {
            logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size, h));
            let entry = &self.arr[h % self.max_size];
            match entry.key {
                Some(cur_key) => {
                    if cur_key == key || cur_key.is_empty() {
                        logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                        return h % self.max_size;
                    } else {
                        logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {:?}.", cur_key, entry.data));
                    }
                },
                None => {
                    logger.insert_log(LogType::OpenHash, 0, "The cell is empty!");
                    return h % self.max_size;
                }
            }
            h = crate::hash::rehash(h);
        }
    }

    pub fn insert(&mut self, logger: Arc<Logger>, key: &'static str, data: &'static str) {
        logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {} and data = {}.", key, data));
        logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size));

        check!(((self.cur_size as f32) / self.max_size as f32) < LOAD_FACTOR + EPS);

        self.cur_size += 1;

        if ((self.cur_size as f32) / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density in above the load factor. New max size is {}.", self.max_size));

            let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; self.max_size]);

            for h in 0..self.max_size / 2 {
                if let Some(cur_key) = old_arr[h].key {
                    let pos = self.query(logger.clone(), cur_key);
                    self.arr[pos] = old_arr[h].clone();
                }
            }
        }

        let cell_index = self.query(logger.clone(), key);
        let cell = &mut self.arr[cell_index];

        check!(cell.key.is_none());

        logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size));
        cell.key = Some(key);
        cell.data = Some(data);
    }

    pub fn find(&self, logger: Arc<Logger>, key: &str) -> Option<&'static str> {
        logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key));

        let cell_index = self.query(logger.clone(), key);
        let cell = &self.arr[cell_index];

        check!(cell.key.is_some());

        logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {:?}.", cell.data));
        cell.data
    }

    pub fn free_open_hash_table(&mut self, logger: Arc<Logger>) {
        logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        // In Rust, memory is automatically managed, so we don't need to manually free memory.
    }
}
```

Finally, we will implement the `cuckoohash.rs` file, which handles operations for the cuckoo hash table.

### FILE: src/cuckoohash.rs
```rust
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::hash;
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
    pub fn new(logger: Arc<Logger>, initial_size: usize) -> Arc<RwLock<Self>> {
        logger.insert_log(LogType::CuckooHash, 5, format_args!("Creating a new table with max size = {}.", initial_size));

        check!(initial_size >= 2);
        check!(initial_size as u32 != crate::hash::POWER && initial_size as u32 != crate::hash::ALTERNATIVE_POWER);

        let arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size / 2];
        Arc::new(RwLock::new(Self {
            cur_size: 0,
            cur_marker: 0,
            max_size: (initial_size / 2) as u32,
            first_arr: arr.clone(),
            second_arr: arr,
        }))
    }

    pub fn insert(&mut self, logger: Arc<Logger>, key: &'static str, data: &'static str) {
        logger.insert_log(LogType::CuckooHash, 4, format_args!("Inserting key = {}, data = {}.", key, data));

        self.cur_marker += 1;
        logger.insert_log(LogType::CuckooHash, 3, format_args!("Table size = {}, max size = {} and the new marker = {}.", self.cur_size, self.max_size, self.cur_marker));

        if (1. + self.cur_size as f32) > (self.max_size as f32 * LOAD_FACTOR) {
            logger.insert_log(LogType::CuckooHash, 4, "Table fillness is above the load factor and it needs to be resized.");
            self.resize(logger.clone());
            logger.insert_log(LogType::CuckooHash, 2, format_args!("Finished with resizing, continuing with key = {}, data = {}.", key, data));
        }

        self.cur_size += 1;
        let first_entry = self.get_first_entry(logger.clone(), key);
        if self.try_to_store(logger.clone(), key, data, first_entry) {
            return;
        }

        let second_entry = self.get_second_entry(logger.clone(), key);
        if self.try_to_store(logger.clone(), key, data, second_entry) {
            return;
        }

        let mut key = key;
        let mut data = data;
        loop {
            self.swap_key_data_entry(logger.clone(), &mut key, &mut data, first_entry);
            first_entry.marker = self.cur_marker;

            let second_entry = self.get_second_entry(logger.clone(), key);
            if second_entry.marker == self.cur_marker {
                logger.insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.");
                self.refill(logger.clone());
                self.insert(logger.clone(), key, data);
                break;
            }

            if self.try_to_store(logger.clone(), key, data, second_entry) {
                break;
            }

            self.swap_key_data_entry(logger.clone(), &mut key, &mut data, second_entry);
            second_entry.marker = self.cur_marker;

            let first_entry = self.get_first_entry(logger.clone(), key);
            if first_entry.marker == self.cur_marker {
                logger.insert_log(LogType::CuckooHash, 5, "A cycle has been detected and the table needs to be recreated.");
                self.refill(logger.clone());
                self.insert(logger.clone(), key, data);
                break;
            }

            if self.try_to_store(logger.clone(), key, data, first_entry) {
                break;
            }
        }
    }

    pub fn find(&self, logger: Arc<Logger>, key: &str) -> Option<&'static str> {
        logger.insert_log(LogType::CuckooHash, 3, format_args!("Looking for key = {}.", key));

        let entry = self.get_first_entry(logger.clone(), key);
        if entry.key.is_some() && crate::hash::compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
            logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the first array. Returning data = {:?}.", entry.data));
            return entry.data;
        }

        logger.insert_log(LogType::CuckooHash, 2, "The key is not found in the first array.");
        let entry = self.get_second_entry(logger.clone(), key);
        check!(entry.key.is_some() && crate::hash::compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal);

        logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the second array. Returning data = {:?}.", entry.data));
        entry.data
    }

    fn resize(&mut self, logger: Arc<Logger>) {
        self.recreate(logger, self.max_size * 2);
    }

    fn refill(&mut self, logger: Arc<Logger>) {
        self.recreate(logger, self.max_size + 1);
    }

    fn recreate(&mut self, logger: Arc<Logger>, new_size: u32) {
        logger.insert_log(LogType::CuckooHash, 4, format_args!("Recreating the table with new max size = {}.", new_size * 2));

        check!(new_size > 0);
        check!((new_size as f32 * LOAD_FACTOR + EPS) > self.cur_size as f32);

        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        let old_size = self.max_size;

        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.max_size = new_size;

        for i in 0..old_size {
            let cur_entry = &old_first[i as usize];
            if cur_entry.key.is_some() {
                self.insert(logger.clone(), cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }

        for i in 0..old_size {
            let cur_entry = &old_second[i as usize];
            if cur_entry.key.is_some() {
                self.insert(logger.clone(), cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }
    }

    fn get_first_entry(&self, logger: Arc<Logger>, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h));

        let ret = &mut self.first_arr[hh as usize];
        logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {:?}, marker = {}.", ret.key.unwrap_or(""), ret.data.unwrap_or(""), ret.marker));

        ret
    }

    fn get_second_entry(&self, logger: Arc<Logger>, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h));

        let ret = &mut self.second_arr[hh as usize];
        logger.insert_log(LogType::CuckooHash, 1, format_args!("Found key = {}, data = {:?}, marker = {}.", ret.key.unwrap_or(""), ret.data.unwrap_or(""), ret.marker));

        ret
    }

    fn try_to_store(&mut self, logger: Arc<Logger>, key: &'static str, data: &'static str, entry: &mut CuckooEntry) -> bool {
        logger.insert_log(LogType::CuckooHash, 0, format_args!("Trying to store key = {}, data = {} ...", key, data));

        if entry.key.is_none() {
            logger.insert_log(LogType::CuckooHash, 0, "...success.");

            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            logger.insert_log(LogType::CuckooHash, 0, "...failure.");

            check!(crate::hash::compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal);
            false
        }
    }

    fn swap_key_data_entry(&mut self, logger: Arc<Logger>, key: &mut &'static str, data: &mut &'static str, entry: &mut CuckooEntry) {
        logger.insert_log(LogType::CuckooHash, 2, format_args!("Swapping key = {}, data = {} with key = {}, data = {}.", *key, *data, entry.key.unwrap_or(""), entry.data.unwrap_or("")));

        check!(key.is_some() && data.is_some() && entry.key.is_some());

        let swap_key = entry.key.unwrap();
        let swap_data = entry.data.unwrap();
        entry.key = Some(*key);
        entry.data = Some(*data);
        *key = swap_key;
        *data = swap_data;
    }

    pub fn free_cuckoo_hash_table(&mut self, logger: Arc<Logger>) {
        logger.insert_log(LogType::CuckooHash, 5, format_args!("Deleting hash table with current size = {}, maximum size = {}.", self.cur_size, self.max_size));
        // In Rust, memory is automatically managed, so we don't need to manually free memory.
    }
}
```

This completes the translation of the C project into safe, idiomatic Rust. Each file has been updated to maintain the same functionality while adhering to Rust's safety guarantees and idioms.