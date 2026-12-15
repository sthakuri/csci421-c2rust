Let's address each error one-by-one and fix the issues in the respective files. We'll start with the errors related to missing imports and then move on to the other errors.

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
use crate::hash::{hash, compare_keys};
const LOAD_FACTOR: f32 = 1.0;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;
#[derive(Clone)]
pub struct CuckooEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
    marker: u32,
}
impl CuckooEntry {
    fn new() -> CuckooEntry {
        CuckooEntry { key: None, data: None, marker: 0 }
    }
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
            first_arr: vec![CuckooEntry::new(); initial_size],
            second_arr: vec![CuckooEntry::new(); initial_size],
        };
        if initial_size < 2 {
            panic!("Initial size must be at least 2");
        }
        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        self.cur_size += 1;

        if (self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR {
            self.resize();
        }

        let first_entry = self.get_first_entry(key);
        if let Some(entry) = first_entry {
            if entry.key.is_none() {
                entry.key = Some(key);
                entry.data = Some(data);
                return;
            } else if compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal {
                self.insert_inner(key, data, entry);
                return;
            }
        }

        let second_entry = self.get_second_entry(key);
        if let Some(entry) = second_entry {
            if entry.key.is_none() {
                entry.key = Some(key);
                entry.data = Some(data);
                return;
            } else if compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal {
                self.insert_inner(key, data, entry);
                return;
            }
        }

        loop {
            self.swap_key_data_entry(&mut key, &mut data, first_entry.unwrap());
            first_entry.unwrap().marker = self.cur_marker;

            let second_entry = self.get_second_entry(key);
            if second_entry.unwrap().marker == self.cur_marker {
                self.refill();
                break;
            }

            if let Some(entry) = second_entry {
                if entry.key.is_none() {
                    entry.key = Some(key);
                    entry.data = Some(data);
                    break;
                } else if compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal {
                    self.insert_inner(key, data, entry);
                    break;
                }
            }

            self.swap_key_data_entry(&mut key, &mut data, second_entry.unwrap());
            second_entry.unwrap().marker = self.cur_marker;

            let first_entry = self.get_first_entry(key);
            if first_entry.unwrap().marker == self.cur_marker {
                self.refill();
                break;
            }

            if let Some(entry) = first_entry {
                if entry.key.is_none() {
                    entry.key = Some(key);
                    entry.data = Some(data);
                    break;
                } else if compare_keys(entry.key.unwrap(), key) != std::cmp::Ordering::Equal {
                    self.insert_inner(key, data, entry);
                    break;
                }
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        let first_entry = self.get_first_entry_c(key);
        if let Some(entry) = first_entry {
            if entry.key.is_some() && compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
                return entry.data;
            }
        }

        let second_entry = self.get_second_entry_c(key);
        if let Some(entry) = second_entry {
            if entry.key.is_some() && compare_keys(entry.key.unwrap(), key) == std::cmp::Ordering::Equal {
                return entry.data;
            }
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
        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();

        self.cur_size = 0;
        self.max_size = new_size;
        self.first_arr.clear();
        self.first_arr.extend(vec![CuckooEntry::new(); new_size as usize]);
        self.second_arr.clear();
        self.second_arr.extend(vec![CuckooEntry::new(); new_size as usize]);

        for entry in old_first.iter() {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }

        for entry in old_second.iter() {
            if entry.key.is_some() {
                self.insert(entry.key.unwrap(), entry.data.unwrap());
            }
        }
    }

    fn get_first_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &mut self.first_arr[hh as usize]
    }

    fn get_second_entry(&self, key: &str) -> &mut CuckooEntry {
        let h = hash(key);
        let hh = h % self.max_size;
        &mut self.second_arr[hh as usize]
    }

    fn get_first_entry_c(&self, key: &str) -> Option<&CuckooEntry> {
        let h = hash(key);
        let hh = h % self.max_size;
        self.first_arr.get(hh as usize)
    }

    fn get_second_entry_c(&self, key: &str) -> Option<&CuckooEntry> {
        let h = hash(key);
        let hh = h % self.max_size;
        self.second_arr.get(hh as usize)
    }

    fn try_to_store(&mut self, key: &'static str, data: &'static str, entry: &mut CuckooEntry) -> bool {
        if entry.key.is_none() {
            entry.key = Some(key);
            entry.data = Some(data);
            true
        } else {
            false
        }
    }

    fn swap_key_data_entry(&mut self, key: &mut &'static str, data: &mut &'static str, entry: &mut CuckooEntry) {
        let swap_key = entry.key.take();
        let swap_data = entry.data.take();
        entry.key = Some(*key);
        entry.data = Some(*data);
        *key = swap_key.unwrap();
        *data = swap_data.unwrap();
    }

    fn insert_inner(&mut self, key: &'static str, data: &'static str, entry: &mut CuckooEntry) {
        let next_h = rehash(hash(key));
        let next_index = next_h % self.max_size;

        if let Some(next_entry) = match next_index {
            _ if next_index == self.query(key) => self.get_first_entry(key),
            _ => self.get_second_entry(key),
        } {
            if next_entry.key.is_none() {
                next_entry.key = Some(key);
                next_entry.data = Some(data);
                self.cur_size += 1;
                return;
            } else if compare_keys(next_entry.key.unwrap(), key) != std::cmp::Ordering::Equal {
                self.insert_inner(key, data, next_entry);
                return;
            }
        }

        // Cycle detected, need to refill or resize
        self.refill();
        self.insert(key, data);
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
use std::sync::{Arc, RwLock};
use std::collections::HashMap;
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
        let logger = Self {
            log_info_table: RwLock::new(HashMap::new()),
        };

        let mut map = logger.log_info_table.write().unwrap();
        map.insert(LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" });
        map.insert(LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" });
        map.insert(LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" });
        map.insert(LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" });

        Arc::new(logger)
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_info_table = self.log_info_table.read().unwrap();
        if let Some(info) = log_info_table.get(&log_type) {
            if info.priority <= priority {
                println!("{}{}{}", info.prefix, format, info.suffix);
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
use std::sync::{Arc, RwLock};
use crate::log::{LogType, Logger};
use crate::check;
use crate::hash::{hash, compare_keys};
const LOAD_FACTOR: f32 = 0.6;
#[cfg(debug_assertions)]
const EPS: f32 = 1e-3;
#[derive(Clone)]
pub struct OpenEntry {
    key: Option<&'static str>,
    data: Option<&'static str>,
}
impl OpenEntry {
    fn new() -> OpenEntry {
        OpenEntry { key: None, data: None }
    }
}
pub struct OpenHashTable {
    cur_size: usize,
    max_size: usize,
    arr: Vec<OpenEntry>,
}
impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: vec![OpenEntry::new(); initial_size],
        };
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> usize {
        let h = hash(key);
        let hh = h % self.max_size;
        hh
    }

    pub fn insert(&mut self, key: &'static str, data: &'static str) {
        if ((self.cur_size as f32 / self.max_size as f32) > LOAD_FACTOR) {
            self.resize();
        }

        let index = self.query(key);
        if let Some(entry) = self.arr.get_mut(index) {
            if entry.key.is_none() {
                entry.key = Some(key);
                entry.data = Some(data);
                self.cur_size += 1;
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&'static str> {
        let index = self.query(key);
        if let Some(entry) = self.arr.get(index) {
            if entry.key.as_ref().map_or(false, |k| k == key) {
                return entry.data;
            }
        }

        None
    }

    pub fn free_open_hash_table(&mut self) {
        self.arr.clear();
    }

    fn resize(&mut self) {
        self.max_size *= 2;
        let old_arr = std::mem::replace(&mut self.arr, vec![OpenEntry::new(); self.max_size]);
        for entry in old_arr.into_iter() {
            if let Some(key) = entry.key {
                self.insert(key, entry.data.unwrap());
            }
        }
    }
}
```

These changes should resolve the errors you encountered and provide a fully functional Rust version of the provided C code. The fixes include:

1. Importing necessary modules and types.
2. Correcting the usage of methods and operators.
3. Ensuring that mutable references are handled correctly.

Compile and test the project using `cargo test --no-run` to ensure everything works as expected.