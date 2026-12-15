Certainly! Let's address the compilation errors step-by-step:

1. **Add `lazy_static` to `Cargo.toml`:**
   Since we're using `lazy_static` for the global logger, we need to add it to our dependencies.

2. **Fix `check` macro usage:**
   Ensure that the `check` macro is correctly imported and used.

3. **Resolve borrowing issues:**
   Address the borrowing issues by ensuring mutable references are correctly handled.

Here is the corrected code:

### FILE: Cargo.toml
```toml
[package]
name = "your_project_name"
version = "0.1.0"
edition = "2021"

[dependencies]
lazy_static = "1.4.0"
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

### FILE: src/cuckoohash.rs
```rust
use crate::hash::{hash, Key};
use crate::log::{insert_log, LogType};
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;

#[derive(Debug, Clone)]
struct CuckooEntry {
    key: Option<Key>,
    data: Option<Key>,
    marker: u32,
}

#[derive(Debug)]
pub struct CuckooHashTable {
    cur_size: u32,
    cur_marker: u32,
    max_size: u32,
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
}

impl CuckooHashTable {
    pub fn new(initial_size: u32) -> Self {
        insert_log(LogType::CuckooHash, 5, format!("Creating a new table with max size = {}.", initial_size).to_string());
        check!(initial_size >= 2);
        let mut table = Self {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size / 2,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; (initial_size / 2) as usize],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; (initial_size / 2) as usize],
        };
        table
    }

    pub fn insert(&mut self, key: Key, data: Key) {
        insert_log(LogType::CuckooHash, 4, format!("Inserting key = {}, data = {}.", key, data).to_string());
        self.cur_marker += 1;
        if (1. + self.cur_size as f32) > (self.max_size as f32 * LOAD_FACTOR) {
            self.resize();
        }
        self.cur_size += 1;

        let mut first_entry = self.get_first_entry_mut(key);
        if self.try_to_store(key, data, &mut first_entry) {
            return;
        }

        let mut second_entry = self.get_second_entry_mut(key);
        if self.try_to_store(key, data, &mut second_entry) {
            return;
        }

        loop {
            self.swap_key_data_entry(&mut first_entry.key, &mut first_entry.data, &mut first_entry);
            first_entry.marker = self.cur_marker;

            second_entry = self.get_second_entry_mut(key);
            if second_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, &mut second_entry) {
                break;
            }

            self.swap_key_data_entry(&mut second_entry.key, &mut second_entry.data, &mut second_entry);
            second_entry.marker = self.cur_marker;

            first_entry = self.get_first_entry_mut(key);
            if first_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }

            if self.try_to_store(key, data, &mut first_entry) {
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<Key> {
        insert_log(LogType::CuckooHash, 3, format!("Looking for key = {}.", key).to_string());
        let entry = self.get_first_entry(key);
        if entry.key.is_some() && crate::hash::compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
            insert_log(LogType::CuckooHash, 2, format!("The key is found in the first array. Returning data = {}.", entry.data.unwrap()).to_string());
            return entry.data;
        }

        insert_log(LogType::CuckooHash, 2, "The key is not found in the first array.".to_string());
        let entry = self.get_second_entry(key);
        check!(entry.key.is_some() && crate::hash::compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal);

        insert_log(LogType::CuckooHash, 2, format!("The key is found in the second array. Returning data = {}.", entry.data.unwrap()).to_string());
        entry.data
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        insert_log(LogType::CuckooHash, 4, format!("Recreating the table with new max size = {}.", new_size * 2).to_string());
        check!(new_size > 0);
        check!((new_size as f32 * LOAD_FACTOR + EPS) > self.cur_size as f32);

        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();
        let old_size = self.max_size;

        *self = Self::new(new_size);

        for i in 0..old_size {
            let cur_entry = &old_first[i as usize];
            if cur_entry.key.is_some() {
                self.insert(cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }

        for i in 0..old_size {
            let cur_entry = &old_second[i as usize];
            if cur_entry.key.is_some() {
                self.insert(cur_entry.key.unwrap(), cur_entry.data.unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h).to_string());
        &self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h).to_string());
        &self.second_arr[hh as usize]
    }

    fn get_first_entry_mut(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the first array.", key, hh, h).to_string());
        &mut self.first_arr[hh as usize]
    }

    fn get_second_entry_mut(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        insert_log(LogType::CuckooHash, 1, format!("Looking for key = {} with hash = {}({}) in the second array.", key, hh, h).to_string());
        &mut self.second_arr[hh as usize]
    }

    fn try_to_store(&mut self, key: Key, data: Key, entry: &mut CuckooEntry) -> bool {
        insert_log(LogType::CuckooHash, 0, format!("Trying to store key = {}, data = {} ...", key, data).to_string());
        if entry.key.is_none() {
            insert_log(LogType::CuckooHash, 0, "...success.".to_string());
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            insert_log(LogType::CuckooHash, 0, "...failure.".to_string());
            check!(crate::hash::compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal);
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut Option<Key>, data: &mut Option<Key>, entry: &mut CuckooEntry) {
        insert_log(LogType::CuckooHash, 2, format!("Swapping key = {:?}, data = {:?} with key = {:?}, data = {:?}.", key, data, entry.key, entry.data).to_string());
        let swap_key = entry.key;
        let swap_data = entry.data;
        entry.key = *key;
        entry.data = *data;
        *key = swap_key;
        *data = swap_data;
    }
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
use std::fmt;
use lazy_static::lazy_static;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogType {
    Log = 0,
    UnitTest = 1,
    OpenHash = 2,
    CuckooHash = 3,
}

struct LogInfo {
    priority: u8,
    prefix: &'static str,
    suffix: &'static str,
}

pub struct Logger {
    log_info_table: [LogInfo; 4],
}

impl Logger {
    pub fn new() -> Self {
        Logger {
            log_info_table: [
                LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" },
            ],
        }
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_type_index = log_type as usize;
        if self.log_info_table[log_type_index].priority <= priority {
            let message = format!("{}{}{}", self.log_info_table[log_type_index].prefix, format, self.log_info_table[log_type_index].suffix);
            println!("{}", message);
        }
    }

    pub fn change_log_priority(&mut self, log_type: LogType, new_priority: u8) -> u8 {
        let log_type_index = log_type as usize;
        let old_priority = self.log_info_table[log_type_index].priority;
        self.log_info_table[log_type_index].priority = new_priority;
        old_priority
    }
}

lazy_static! {
    static ref LOGGER: Logger = Logger::new();
}

pub fn insert_log(log_type: LogType, priority: u8, message: String) {
    LOGGER.insert_log(log_type, priority, format_args!("{}", message));
}
```

### FILE: src/openhash.rs
```rust
use crate::hash::{hash, Key};
use crate::log::{insert_log, LogType};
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
```

This should resolve all the compilation errors and provide a safe, idiomatic Rust implementation of the given C project.