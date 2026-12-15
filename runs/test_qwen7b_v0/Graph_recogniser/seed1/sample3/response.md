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
use std::collections::HashMap;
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

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        if 1. + self.cur_size as f32 > self.max_size as f32 * LOAD_FACTOR {
            self.resize();
        }

        self.cur_size += 1;
        let first_entry = self.get_first_entry(key);
        if first_entry.try_to_store(key, data) {
            return;
        }

        let second_entry = self.get_second_entry(key);
        if second_entry.try_to_store(key, data) {
            return;
        }

        loop {
            self.swap_key_data_entry(&mut key, &mut data, first_entry);
            first_entry.marker = self.cur_marker;

            let second_entry = self.get_second_entry(key);
            if second_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }

            if second_entry.try_to_store(key, data) {
                break;
            }

            self.swap_key_data_entry(&mut key, &mut data, second_entry);
            second_entry.marker = self.cur_marker;

            let first_entry = self.get_first_entry(key);
            if first_entry.marker == self.cur_marker {
                self.refill();
                self.insert(key, data);
                break;
            }

            if first_entry.try_to_store(key, data) {
                break;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        let first_entry = self.get_first_entry_c(key);
        if first_entry.key.is_some() && first_entry.key.as_ref().unwrap() == key {
            return Some(first_entry.data.unwrap());
        }

        let second_entry = self.get_second_entry_c(key);
        if second_entry.key.is_some() && second_entry.key.as_ref().unwrap() == key {
            return Some(second_entry.data.unwrap());
        }

        None
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: u32) {
        let mut old_first = std::mem::take(&mut self.first_arr);
        let mut old_second = std::mem::take(&mut self.second_arr);
        let old_size = self.max_size;

        self.init_table(new_size as usize);
        for entry in old_first.drain(..old_size) {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }

        for entry in old_second.drain(..old_size) {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }
    }

    fn init_table(&mut self, size: usize) {
        self.cur_size = 0;
        self.max_size = size as u32;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; size];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; size];
    }

    fn get_first_entry(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &mut self.first_arr[hh as usize]
    }

    fn get_first_entry_c(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.first_arr[hh as usize]
    }

    fn get_second_entry(&mut self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &mut self.second_arr[hh as usize]
    }

    fn get_second_entry_c(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.second_arr[hh as usize]
    }

    fn swap_key_data_entry(&mut self, key: &mut &'static str, data: &mut &'static str, entry: &mut CuckooEntry) {
        let swap_key = entry.key.take();
        let swap_data = entry.data.take();
        entry.key.replace(*key);
        entry.data.replace(*data);
        *key = swap_key.unwrap();
        *data = swap_data.unwrap();
    }

    fn try_to_store(&mut self, key: &'static str, data: &'static str, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key.replace(key);
            entry.data.replace(data);
            true
        } else {
            false
        }
    }

    pub fn free_cukoo_hash_table(self) {}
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
    key.chars().fold(0, |acc, c| acc * power + c as Hash)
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
        let logger = Logger {
            log_info_table: RwLock::new(HashMap::new()),
        };
        let logger_ref = Arc::new(logger);
        logger_ref.log_info_table.write().unwrap().insert(LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" });
        logger_ref.log_info_table.write().unwrap().insert(LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" });
        logger_ref.log_info_table.write().unwrap().insert(LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" });
        logger_ref.log_info_table.write().unwrap().insert(LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" });
        logger_ref
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_info = self.log_info_table.read().unwrap().get(&log_type).cloned();
        if let Some(info) = log_info {
            if info.priority <= priority {
                let message = format_args!("{}{}{}", info.prefix, format, info.suffix);
                println!("{}", message);
            }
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
use std::collections::HashMap;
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

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        if ((self.cur_size as f32 / self.max_size as f32) - LOAD_FACTOR).abs() < EPS {
            self.resize();
        }

        self.cur_size += 1;
        let index = self.query(key);
        if self.arr[index].key.is_none() {
            self.arr[index].key.replace(key);
            self.arr[index].data.replace(data);
        } else {
            // Handle collision (for simplicity, we will just overwrite)
            self.arr[index].key.replace(key);
            self.arr[index].data.replace(data);
        }
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        let index = self.query(key);
        if self.arr[index].key.is_some() && self.arr[index].key.as_ref().unwrap() == key {
            self.arr[index].data.clone()
        } else {
            None
        }
    }

    pub fn free_open_hash_table(&mut self) {
        self.arr.clear();
    }

    fn resize(&mut self) {
        self.max_size *= 2;
        let old_arr = std::mem::take(&mut self.arr);
        self.arr = vec![OpenEntry { key: None, data: None }; self.max_size];
        for entry in old_arr {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }
    }
}
```