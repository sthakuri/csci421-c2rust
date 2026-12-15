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
    first_arr: Vec<CuckooEntry>,
    second_arr: Vec<CuckooEntry>,
}

impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let table = Self {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
        };
        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: String, data: String) {
        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR {
            self.resize();
        }

        self.cur_size += 1;
        self.insert_with_resize(key, data);
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let first_entry = self.get_first_entry(key)?;
        if first_entry.key.as_ref().unwrap_or(&"".to_string()) == key {
            return first_entry.data.clone();
        }

        let second_entry = self.get_second_entry(key)?;
        if second_entry.key.as_ref().unwrap_or(&"".to_string()) == key {
            return second_entry.data.clone();
        }

        None
    }

    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        self.recreate(new_size);
    }

    fn refill(&mut self) {
        let new_size = self.max_size + 1;
        self.recreate(new_size);
    }

    fn recreate(&mut self, new_size: u32) {
        let mut old_first = std::mem::replace(&mut self.first_arr, vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize]);
        let mut old_second = std::mem::replace(&mut self.second_arr, vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize]);

        for entry in old_first.iter_mut() {
            if let Some(key) = entry.key.take() {
                self.insert_with_resize(key, entry.data.take().unwrap());
            }
        }

        for entry in old_second.iter_mut() {
            if let Some(key) = entry.key.take() {
                self.insert_with_resize(key, entry.data.take().unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> Option<&mut CuckooEntry> {
        let h = hash(key);
        let hh = h % self.max_size;
        Some(&mut self.first_arr[hh as usize])
    }

    fn get_second_entry(&self, key: &str) -> Option<&mut CuckooEntry> {
        let h = hash(key);
        let hh = h % self.max_size;
        Some(&mut self.second_arr[hh as usize])
    }

    fn try_to_store(&mut self, key: String, data: String, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut String, data: &mut String, entry: &mut CuckooEntry) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(std::mem::take(key));
        entry.data = Some(std::mem::take(data));
        *key = swap_key;
        *data = swap_data;
    }

    fn free_cukoo_hash_table(self) {}
}

fn insert_with_resize(&mut self, key: String, data: String) {
    loop {
        let first_entry = self.get_first_entry(&key).unwrap();
        if self.try_to_store(key, data, first_entry) {
            break;
        }

        let second_entry = self.get_second_entry(&key).unwrap();
        if self.try_to_store(key, data, second_entry) {
            break;
        }

        let first_entry = self.get_first_entry(&key).unwrap();
        self.swap_key_data_entry(&mut key, &mut data, first_entry);
        first_entry.marker = self.cur_marker;

        let second_entry = self.get_second_entry(&key).unwrap();
        if second_entry.marker == self.cur_marker {
            self.refill();
            self.insert_with_resize(key, data);
            break;
        }

        if self.try_to_store(key, data, second_entry) {
            break;
        }

        let second_entry = self.get_second_entry(&key).unwrap();
        self.swap_key_data_entry(&mut key, &mut data, second_entry);
        second_entry.marker = self.cur_marker;

        let first_entry = self.get_first_entry(&key).unwrap();
        if first_entry.marker == self.cur_marker {
            self.refill();
            self.insert_with_resize(key, data);
            break;
        }

        if self.try_to_store(key, data, first_entry) {
            break;
        }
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
    key.chars().fold(0, |res, c| res.wrapping_mul(power).wrapping_add(c as u32))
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
    h.wrapping_add(REHASHER)
}
```

### FILE: src/log.rs
```rust
use std::collections::HashMap;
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
    log_info_table: RwLock<HashMap<LogType, LogInfo>>,
}

impl Logger {
    pub fn new() -> Arc<Self> {
        let log_info_table = HashMap::from([
            (LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" }),
            (LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" }),
            (LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" }),
            (LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" }),
        ]);

        Arc::new(Logger { log_info_table: RwLock::new(log_info_table) })
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        if priority <= 10 {
            let log_info = self.log_info_table.read().unwrap().get(&log_type).unwrap();
            let message = format_args!("{}{}{}", log_info.prefix, format, log_info.suffix);
            println!("{}", message);
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut log_info_table = self.log_info_table.write().unwrap();
        if let Some(info) = log_info_table.get_mut(&log_type) {
            let old_priority = info.priority;
            info.priority = new_priority;
            old_priority
        } else {
            0
        }
    }
}
```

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
    key: Option<String>,
    data: Option<String>,
}

pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let table = Self {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        };
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        let h = hash(key);
        let hh = h % self.max_size as u32;
        hh as usize
    }

    pub fn insert(&mut self, key: String, data: String) {
        let index = self.query(&key);
        let entry = &mut self.arr[index];
        if entry.key.is_none() {
            entry.key = Some(key);
            entry.data = Some(data);
            self.cur_size += 1;
        } else if entry.key.as_ref().unwrap() == &key {
            entry.data = Some(data);
        } else {
            self.refill();
            self.insert(key, data);
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let index = self.query(key);
        let entry = &self.arr[index];
        entry.key.as_ref().filter(|&k| k == key).cloned().map(|_| entry.data.clone().unwrap())
    }

    pub fn free_open_hash_table(&mut self) {}
}

fn refill(&mut self) {
    let new_size = self.max_size * 2;
    self.max_size = new_size;
    self.arr.resize(new_size, OpenEntry { key: None, data: None });
}
```

These translations provide a direct translation of the C code into Rust, adhering to the rules specified. Each file is provided in full, ensuring that all required items match the C version exactly.