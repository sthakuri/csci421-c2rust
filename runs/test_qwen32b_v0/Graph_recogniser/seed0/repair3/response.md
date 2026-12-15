Certainly! Let's address the issues step-by-step:

1. **Macro Import Issue**: The `check` macro is defined in `src/check.rs` as a macro, but we are importing it as a module. We need to import it correctly as a macro.

2. **Mutable Borrow Issue**: The compiler is complaining about borrowing `first_entry` and `second_entry` more than once. We can avoid this by using temporary variables or by restructuring the code.

3. **Immutable Variable Assignment Issue**: The compiler is warning that we are trying to reassign immutable variables. We need to declare these variables as mutable.

4. **Lifetime Issue**: The `hash` function requires a static lifetime for the key, but we are passing a borrowed string slice. We need to adjust the code to ensure the key has the correct lifetime.

Let's fix these issues and provide the corrected files.

### FILE: src/cuckoohash.rs
```rust
use crate::hash::{hash, Key, Data, POWER, ALTERNATIVE_POWER};
use crate::log::{LogType, Logger};
use crate::check;
use std::sync::{Arc, RwLock};

const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Clone)]
pub struct CuckooEntry {
    key: Option<Key>,
    data: Option<Data>,
    marker: u32,
}

pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
    logger: Arc<Logger>,
}

impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let logger = Logger::new();
        let max_size = (initial_size as f32 / LOAD_FACTOR) as u32;
        let mut table = CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; max_size as usize],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; max_size as usize],
            logger: logger.clone(),
        };
        table.logger.insert_log(LogType::CuckooHash, 5, format_args!("Creating a new table with max size = {}.", max_size).into());
        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: Key, data: Data) {
        self.cur_marker += 1;
        self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Inserting key = {}, data = {}.", key, data).into());
        if (self.cur_size as f32 + 1.0) > (self.max_size as f32 * LOAD_FACTOR) {
            self.resize();
        }
        self.cur_size += 1;
        let first_index = self.get_index(key, &self.first_arr);
        let mut first_entry = self.first_arr[first_index].clone();
        if self.try_to_store(key, data, &mut first_entry) {
            self.first_arr[first_index] = first_entry;
            return;
        }
        let second_index = self.get_index(key, &self.second_arr);
        let mut second_entry = self.second_arr[second_index].clone();
        if self.try_to_store(key, data, &mut second_entry) {
            self.second_arr[second_index] = second_entry;
            return;
        }
        loop {
            let mut key_swap = first_entry.key.unwrap_or("");
            let mut data_swap = first_entry.data.unwrap_or("");
            self.swap_key_data_entry(&mut key_swap, &mut data_swap, &mut first_entry);
            first_entry.marker = self.cur_marker;
            self.first_arr[first_index] = first_entry.clone();

            let second_index = self.get_index(key, &self.second_arr);
            let mut second_entry = self.second_arr[second_index].clone();
            if second_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }
            if self.try_to_store(key, data, &mut second_entry) {
                self.second_arr[second_index] = second_entry;
                break;
            }

            let mut key_swap = second_entry.key.unwrap_or("");
            let mut data_swap = second_entry.data.unwrap_or("");
            self.swap_key_data_entry(&mut key_swap, &mut data_swap, &mut second_entry);
            second_entry.marker = self.cur_marker;
            self.second_arr[second_index] = second_entry.clone();

            let first_index = self.get_index(key, &self.first_arr);
            let mut first_entry = self.first_arr[first_index].clone();
            if first_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }
            if self.try_to_store(key, data, &mut first_entry) {
                self.first_arr[first_index] = first_entry;
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<Data> {
        let first_index = self.get_index(key, &self.first_arr);
        let entry = &self.first_arr[first_index];
        if let Some(k) = entry.key {
            if k == key {
                self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the first array. Returning data = {}.", entry.data.unwrap()).into());
                return entry.data;
            }
        }
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is not found in the first array.").into());
        let second_index = self.get_index(key, &self.second_arr);
        let entry = &self.second_arr[second_index];
        check!(entry.key.is_some() && entry.key.unwrap() == key);
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("The key is found in the second array. Returning data = {}.", entry.data.unwrap()).into());
        entry.data
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        self.logger.insert_log(LogType::CuckooHash, 4, format_args!("Recreating the table with new max size = {}.", new_size * 2).into());
        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        let old_size = self.max_size;
        self.max_size = new_size;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.cur_size = 0;
        for entry in old_first {
            if let Some(k) = entry.key {
                self.insert(k, entry.data.unwrap());
            }
        }
        for entry in old_second {
            if let Some(k) = entry.key {
                self.insert(k, entry.data.unwrap());
            }
        }
    }

    fn get_index(&self, key: &str, arr: &Vec<CuckooEntry>) -> usize {
        let h = hash(key);
        let hh = h % self.max_size;
        self.logger.insert_log(LogType::CuckooHash, 1, format_args!("Looking for key = {} with hash = {}({}) in the array.", key, hh, h).into());
        hh as usize
    }

    fn try_to_store(&mut self, key: Key, data: Data, entry: &mut CuckooEntry) -> bool {
        self.logger.insert_log(LogType::CuckooHash, 0, format_args!("Trying to store key = {}, data = {} ...", key, data).into());
        if entry.key.is_none() {
            self.logger.insert_log(LogType::CuckooHash, 0, format_args!("...success.").into());
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            self.logger.insert_log(LogType::CuckooHash, 0, format_args!("...failure.").into());
            check!(entry.key.unwrap() != key);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut Key, data: &mut Data, entry: &mut CuckooEntry) {
        self.logger.insert_log(LogType::CuckooHash, 2, format_args!("Swapping key = {:?}, data = {:?} with key = {:?}, data = {:?}.", key, data, entry.key, entry.data).into());
        std::mem::swap(key, &mut entry.key);
        std::mem::swap(data, &mut entry.data);
    }

    pub fn free_cuckoo_hash_table(&mut self) {
        self.logger.insert_log(LogType::CuckooHash, 5, format_args!("Deleting hash table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        self.first_arr.clear();
        self.second_arr.clear();
    }
}
```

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
    let mut res = 0;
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

### FILE: src/log.rs
```rust
use std::sync::{Arc, RwLock};
use std::fmt;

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
    log_info_table: RwLock<[LogInfo; 4]>,
}

impl Logger {
    pub fn new() -> Arc<Self> {
        let log_info_table = [
            LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" },
        ];
        Arc::new(Logger {
            log_info_table: RwLock::new(log_info_table),
        })
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_info_table = self.log_info_table.read().unwrap();
        let cur_log_info = &log_info_table[log_type as usize];

        if cur_log_info.priority <= priority {
            println!("{}{}{}", cur_log_info.prefix, format, cur_log_info.suffix);
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut log_info_table = self.log_info_table.write().unwrap();
        let old_priority = log_info_table[log_type as usize].priority;
        log_info_table[log_type as usize].priority = new_priority;
        old_priority
    }
}
```

### FILE: src/openhash.rs
```rust
use crate::hash::{hash, rehash, Key, Data};
use crate::log::{LogType, Logger};
use crate::check;
use std::sync::{Arc, RwLock};

const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Clone)]
pub struct OpenEntry {
    key: Option<Key>,
    data: Option<Data>,
}

pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
    logger: Arc<Logger>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let logger = Logger::new();
        let mut table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
            logger: logger.clone(),
        };
        table.logger.insert_log(LogType::OpenHash, 5, format_args!("Creating a new table with max size = {}.", initial_size).into());
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        self.logger.insert_log(LogType::OpenHash, 1, format_args!("Query in an with key = {}.", key).into());
        check!(key != crate::hash::EMPTY_KEY.unwrap());
        let mut h = hash(key);
        loop {
            self.logger.insert_log(LogType::OpenHash, 0, format_args!("Trying a cell with hash = {}({}).", h % self.max_size as u32, h).into());
            let index = h % self.max_size as u32;
            let entry = &self.arr[index as usize];
            if let Some(cur_key) = entry.key {
                if cur_key == key {
                    self.logger.insert_log(LogType::OpenHash, 0, format_args!("The cell is empty!").into());
                    return index as usize;
                } else {
                    self.logger.insert_log(LogType::OpenHash, 0, format_args!("Collision! Cell: key = {}, data = {:?}.", cur_key, entry.data).into());
                }
            } else {
                self.logger.insert_log(LogType::OpenHash, 0, format_args!("The cell is empty!").into());
                return index as usize;
            }
            h = rehash(h);
        }
    }

    pub fn insert(&mut self, key: Key, data: Data) {
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Trying to insert a key = {}, data = {}.", key, data).into());
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        check!((self.cur_size as f32 / self.max_size as f32) < LOAD_FACTOR + EPS);
        self.cur_size += 1;
        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
            self.max_size *= 2;
            self.logger.insert_log(LogType::OpenHash, 4, format_args!("Table's density in above the load factor. New max size is {}.", self.max_size).into());
            let old_arr = self.arr.clone();
            self.arr = vec![OpenEntry { key: None, data: None }; self.max_size];
            for entry in old_arr {
                if let Some(k) = entry.key {
                    let index = self.query(k);
                    self.arr[index] = entry;
                }
            }
        }
        let index = self.query(key);
        let mut entry = self.arr[index].clone();
        check!(entry.key.is_none());
        self.logger.insert_log(LogType::OpenHash, 4, format_args!("Inserting key = {}, data = {}. Current size = {}, maximum size = {}.", key, data, self.cur_size, self.max_size).into());
        entry.key = Some(key);
        entry.data = Some(data);
        self.arr[index] = entry;
    }

    pub fn find(&self, key: &str) -> Option<Data> {
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Looking for a key = {}.", key).into());
        let index = self.query(key);
        let entry = &self.arr[index];
        check!(entry.key.is_some());
        self.logger.insert_log(LogType::OpenHash, 2, format_args!("Returning data = {:?}.", entry.data).into());
        entry.data
    }

    pub fn free_open_hash_table(&mut self) {
        self.logger.insert_log(LogType::OpenHash, 3, format_args!("Deleting a table with current size = {}, maximum size = {}.", self.cur_size, self.max_size).into());
        self.arr.clear();
    }
}
```

### FILE: src/check.rs
```rust
#[cfg(debug_assertions)]
macro_rules! check {
    ($x:expr) => {
        assert!($x);
    };
}
#[cfg(not(debug_assertions))]
macro_rules! check {
    ($x:expr) => {
        (); // No-op in release mode
    };
}
#[cfg(debug_assertions)]
macro_rules! debugin {
    ($stm:stmt) => {
        $stm
    };
}
#[cfg(not(debug_assertions))]
macro_rules! debugin {
    ($stm:stmt) => {
        (); // No-op in release mode
    };
}
```

### FILE: src/defs.rs
```rust
/// Returns the number of elements in an array.
/// This is a Rust equivalent of the COUNTOF macro in C.
#[macro_export]
macro_rules! countof {
    ($array:expr) => {
        $array.len()
    };
}
```

These corrections should resolve the compilation errors and ensure that the Rust code behaves as expected.