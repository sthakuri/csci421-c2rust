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
        Arc::new(RwLock::new(CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
            second_arr: vec![CuckooEntry { key: None, data: None, marker: 0 }; initial_size],
        }))
    }
    pub fn insert(&mut self, key: String, data: String) {
        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR + EPS {
            self.resize();
        }

        let key_clone = key.clone();
        let data_clone = data.clone();

        if !self.try_to_store(&key_clone, &data_clone, &mut self.get_first_entry(&key_clone)) {
            self.try_to_store(&key_clone, &data_clone, &mut self.get_second_entry(&key_clone));
        }

        self.cur_size += 1;
    }
    pub fn find(&self, key: &str) -> Option<&String> {
        match self.get_first_entry(key) {
            Some(entry) if entry.key.is_some() && entry.key.as_ref().unwrap() == key => Some(entry.data.as_ref().unwrap()),
            _ => self.get_second_entry(key).filter(|entry| entry.key.is_some() && entry.key.as_ref().unwrap() == key).map(|entry| entry.data.as_ref().unwrap()),
        }
    }
    fn resize(&mut self) {
        self.refill();
    }
    fn refill(&mut self) {
        let new_size = self.max_size * 2;
        self.recreate(new_size);
    }
    fn recreate(&mut self, new_size: u32) {
        let mut old_first_arr = std::mem::take(&mut self.first_arr);
        let mut old_second_arr = std::mem::take(&mut self.second_arr);

        self.max_size = new_size;
        self.first_arr.resize(new_size as usize, CuckooEntry { key: None, data: None, marker: 0 });
        self.second_arr.resize(new_size as usize, CuckooEntry { key: None, data: None, marker: 0 });

        for entry in old_first_arr.drain(..) {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }

        for entry in old_second_arr.drain(..) {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }
    fn get_first_entry(&self, key: &str) -> &mut CuckooEntry {
        let hash_value = hash(key);
        &mut self.first_arr[hash_value as usize % self.max_size as usize]
    }
    fn get_second_entry(&self, key: &str) -> &mut CuckooEntry {
        let hash_value = hash(key);
        &mut self.second_arr[hash_value as usize % self.max_size as usize]
    }
    fn try_to_store(&mut self, key: &str, data: &str, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key.to_string());
            entry.data = Some(data.to_string());
            true
        } else {
            false
        }
    }
    fn swap_key_data_entry(&mut self, key: &mut String, data: &mut String, entry: &mut CuckooEntry) {
        let temp_key = entry.key.take();
        let temp_data = entry.data.take();
        entry.key = Some(key.take());
        entry.data = Some(data.take());
        *key = temp_key.unwrap();
        *data = temp_data.unwrap();
    }
    pub fn free_cuckoo_hash_table(self) {}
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
    key.chars().fold(0, |acc, c| acc * power + c as u32)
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
        Arc::new(RwLock::new(Logger {
            log_info_table: RwLock::new(HashMap::from([
                (LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n"}),
                (LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n"}),
                (LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n"}),
                (LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n"}),
            ])),
        }))
    }
    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let mut log_info_table = self.log_info_table.write().unwrap();
        if log_info_table.contains_key(&log_type) && log_info_table[&log_type].priority <= priority {
            let log_info = log_info_table[&log_type];
            println!("{}{}{}", log_info.prefix, format, log_info.suffix);
        }
    }
    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut log_info_table = self.log_info_table.write().unwrap();
        if let Some(log_info) = log_info_table.get_mut(&log_type) {
            let old_priority = log_info.priority;
            log_info.priority = new_priority;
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
        Arc::new(RwLock::new(OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry { key: None, data: None }; initial_size],
        }))
    }
    fn query(&self, key: &str) -> usize {
        let hash_value = hash(key);
        hash_value as usize % self.max_size
    }
    pub fn insert(&mut self, key: String, data: String) {
        let key_clone = key.clone();
        let data_clone = data.clone();

        if (self.cur_size as f32 / self.max_size as f32) >= LOAD_FACTOR + EPS {
            self.resize();
        }

        if self.arr[self.query(&key)].key.is_none() {
            self.arr[self.query(&key)] = OpenEntry { key: Some(key_clone), data: Some(data_clone) };
        } else {
            self.resize();
            self.insert(key_clone, data_clone);
        }

        self.cur_size += 1;
    }
    pub fn find(&self, key: &str) -> Option<&String> {
        self.arr[self.query(key)].key.as_ref().filter(|k| k == key).and_then(|_| self.arr[self.query(key)].data.as_ref())
    }
    pub fn free_open_hash_table(&mut self) {
        self.arr.clear();
    }
    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        let mut old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry { key: None, data: None }; new_size]);

        self.max_size = new_size;

        for entry in old_arr {
            if entry.key.is_some() {
                self.insert(entry.key.take().unwrap(), entry.data.take().unwrap());
            }
        }
    }
}
```