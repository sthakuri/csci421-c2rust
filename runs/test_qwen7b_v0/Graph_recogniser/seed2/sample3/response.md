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
        let mut table = CuckooHashTable {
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
        let first_entry = self.get_first_entry(&key);
        if first_entry.key.is_none() || first_entry.key.as_ref().unwrap() != &key {
            first_entry.key = Some(key.clone());
            first_entry.data = Some(data);
        } else {
            let second_entry = self.get_second_entry(&key);
            if second_entry.key.is_none() || second_entry.key.as_ref().unwrap() != &key {
                second_entry.key = Some(key.clone());
                second_entry.data = Some(data);
            } else {
                loop {
                    self.swap_key_data_entry(&mut key, &mut data, first_entry);
                    first_entry.marker += 1;
                    let second_entry = self.get_second_entry(&key);
                    if second_entry.marker == first_entry.marker {
                        self.refill();
                        break;
                    }
                    if second_entry.key.is_none() || second_entry.key.as_ref().unwrap() != &key {
                        second_entry.key = Some(key.clone());
                        second_entry.data = Some(data);
                        break;
                    }
                    self.swap_key_data_entry(&mut key, &mut data, second_entry);
                    second_entry.marker += 1;
                    let first_entry = self.get_first_entry(&key);
                    if first_entry.marker == second_entry.marker {
                        self.refill();
                        break;
                    }
                    if first_entry.key.is_none() || first_entry.key.as_ref().unwrap() != &key {
                        first_entry.key = Some(key.clone());
                        first_entry.data = Some(data);
                        break;
                    }
                }
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let first_entry = self.get_first_entry(key);
        if first_entry.key.is_some() && first_entry.key.as_ref().unwrap() == key {
            return first_entry.data.clone();
        }
        let second_entry = self.get_second_entry(key);
        if second_entry.key.is_some() && second_entry.key.as_ref().unwrap() == key {
            return second_entry.data.clone();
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
        let old_first = std::mem::take(&mut self.first_arr);
        let old_second = std::mem::take(&mut self.second_arr);
        self.max_size = new_size;
        self.first_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];
        self.second_arr = vec![CuckooEntry { key: None, data: None, marker: 0 }; new_size as usize];

        for entry in old_first.iter_mut() {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }

        for entry in old_second.iter_mut() {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &self.second_arr[hh as usize]
    }

    fn try_to_store(&mut self, key: String, data: String, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key.clone());
            entry.data = Some(data);
            true
        } else {
            false
        }
    }

    fn swap_key_data_entry(
        &mut self,
        key: &mut String,
        data: &mut String,
        entry: &mut CuckooEntry,
    ) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(key.take());
        entry.data = Some(data.take());
        *key = swap_key;
        *data = swap_data;
    }

    pub fn free_cukoo_hash_table(self) {
        drop(self);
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
pub type Key = &str;
pub const EMPTY_KEY: Option<Key> = None;
pub type Data = &str;
pub const EMPTY_DATA: Option<Data> = None;
pub const POWER: Hash = 131;
pub const ALTERNATIVE_POWER: Hash = 171;
pub const REHASHER: Hash = 718841;
/// Computes a hash using the given power value.
pub fn hash_by_power(key: Key, power: Hash) -> Hash {
    key.bytes().fold(0, |res, b| res.wrapping_mul(power).wrapping_add(b as Hash))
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
            log_info_table: RwLock::new(HashMap::from([
                (LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" }),
                (LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" }),
                (LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" }),
                (LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" }),
            ])),
        };
        Arc::new(logger)
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        check!(priority <= 10);
        if let Ok(mut log_info_table) = self.log_info_table.write() {
            if log_info_table.get(&log_type).map_or(false, |info| info.priority <= priority) {
                let log_info = log_info_table.get(&log_type).unwrap();
                println!("{}{}{}", log_info.prefix, format, log_info.suffix);
            }
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        if let Ok(mut log_info_table) = self.log_info_table.write() {
            if let Some(info) = log_info_table.get_mut(&log_type) {
                let old_priority = info.priority;
                info.priority = new_priority;
                old_priority
            } else {
                0
            }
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
        let table = OpenHashTable {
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
        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR {
            self.resize();
        }
        self.cur_size += 1;
        let index = self.query(&key);
        if self.arr[index].key.is_none() || self.arr[index].key.as_ref().unwrap() != &key {
            self.arr[index].key = Some(key.clone());
            self.arr[index].data = Some(data);
        } else {
            loop {
                let entry = &mut self.arr[index];
                self.swap_key_data_entry(&mut key, &mut data, entry);
                let new_index = self.query(&key);
                if new_index == index {
                    self.refill();
                    break;
                }
                if self.arr[new_index].key.is_none() || self.arr[new_index].key.as_ref().unwrap() != &key {
                    self.arr[new_index].key = Some(key.clone());
                    self.arr[new_index].data = Some(data);
                    break;
                }
                self.swap_key_data_entry(&mut key, &mut data, &mut self.arr[new_index]);
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let index = self.query(key);
        if self.arr[index].key.is_some() && self.arr[index].key.as_ref().unwrap() == key {
            return self.arr[index].data.clone();
        }
        None
    }

    pub fn free_open_hash_table(self) {
        drop(self);
    }

    fn resize(&mut self) {
        self.recreate(self.max_size * 2);
    }

    fn refill(&mut self) {
        self.recreate(self.max_size + 1);
    }

    fn recreate(&mut self, new_size: usize) {
        let old_arr = std::mem::take(&mut self.arr);
        self.max_size = new_size;
        self.arr = vec![OpenEntry { key: None, data: None }; new_size];

        for entry in old_arr {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }

    fn swap_key_data_entry(
        &mut self,
        key: &mut String,
        data: &mut String,
        entry: &mut OpenEntry,
    ) {
        let swap_key = entry.key.take().unwrap();
        let swap_data = entry.data.take().unwrap();
        entry.key = Some(key.take());
        entry.data = Some(data.take());
        *key = swap_key;
        *data = swap_data;
    }
}
```

These translations maintain the structure and behavior of the original C code in Rust, adhering to the rules provided. The Rust implementations use the standard library and do not rely on any unsafe operations.