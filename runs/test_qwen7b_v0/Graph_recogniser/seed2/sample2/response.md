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
    first_arr: HashMap<u32, CuckooEntry>,
    second_arr: HashMap<u32, CuckooEntry>,
}

impl CuckooHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let mut table = CuckooHashTable {
            cur_size: 0,
            cur_marker: 0,
            max_size: initial_size as u32,
            first_arr: HashMap::new(),
            second_arr: HashMap::new(),
        };

        if table.max_size < 2 {
            panic!("Initial size must be at least 2");
        }

        Arc::new(RwLock::new(table))
    }

    pub fn insert(&mut self, key: String, data: String) {
        if self.cur_size as f32 > self.max_size as f32 * LOAD_FACTOR {
            self.resize();
        }

        let h1 = hash(&key);
        let h2 = h1 ^ rehash(h1);

        match self.first_arr.entry(h1) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(CuckooEntry {
                    key: Some(key),
                    data: Some(data),
                    marker: self.cur_marker,
                });
                self.cur_size += 1;
            }
            std::collections::hash_map::Entry::Occupied(mut e) => {
                let entry = e.get_mut();
                if entry.key.as_ref().unwrap() == &key {
                    return;
                } else {
                    let (new_key, new_data) = (entry.key.take(), entry.data.take());
                    entry.marker = self.cur_marker;
                    self.insert(new_key.unwrap(), new_data.unwrap());
                    self.insert(key, data);
                }
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&String> {
        let h1 = hash(key);
        let h2 = h1 ^ rehash(h1);

        if let Some(entry) = self.first_arr.get(&h1) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }

        if let Some(entry) = self.second_arr.get(&h2) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }

        None
    }

    fn resize(&mut self) {
        self.refill();
    }

    fn refill(&mut self) {
        let new_size = self.max_size * 2;
        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();

        self.first_arr.clear();
        self.second_arr.clear();
        self.max_size = new_size;

        for (key, data) in old_first {
            self.insert(key.into(), data.into());
        }

        for (key, data) in old_second {
            self.insert(key.into(), data.into());
        }
    }

    fn recreate(&mut self, new_size: u32) {
        let old_first = self.first_arr.clone();
        let old_second = self.second_arr.clone();

        self.first_arr.clear();
        self.second_arr.clear();
        self.max_size = new_size;

        for (key, data) in old_first {
            self.insert(key.into(), data.into());
        }

        for (key, data) in old_second {
            self.insert(key.into(), data.into());
        }
    }

    fn get_first_entry(&self, key: &str) -> &CuckooEntry {
        let h1 = hash(key);
        self.first_arr.get(&h1).unwrap()
    }

    fn get_second_entry(&self, key: &str) -> &CuckooEntry {
        let h2 = hash(key) ^ rehash(hash(key));
        self.second_arr.get(&h2).unwrap()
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

    fn free_cukoo_hash_table(self) {
        // No-op in Rust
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
pub type Key = String;
pub const EMPTY_KEY: Option<Key> = None;
pub type Data = String;
pub const EMPTY_DATA: Option<Data> = None;
pub const POWER: Hash = 131;
pub const ALTERNATIVE_POWER: Hash = 171;
pub const REHASHER: Hash = 718841;

/// Computes a hash using the given power value.
pub fn hash_by_power(key: Key, power: Hash) -> Hash {
    key.bytes().fold(0, |res, b| res.wrapping_mul(power) + b as Hash)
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
    k1.cmp(&k2)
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
        logger.log_info_table.write().unwrap().insert(
            LogType::Log,
            LogInfo {
                priority: 0,
                prefix: "log log:\t",
                suffix: "\n",
            },
        );
        logger.log_info_table.write().unwrap().insert(
            LogType::UnitTest,
            LogInfo {
                priority: 0,
                prefix: "unit testing:\t",
                suffix: "\n",
            },
        );
        logger.log_info_table.write().unwrap().insert(
            LogType::OpenHash,
            LogInfo {
                priority: 0,
                prefix: "open hash table:\t",
                suffix: "\n",
            },
        );
        logger.log_info_table.write().unwrap().insert(
            LogType::CuckooHash,
            LogInfo {
                priority: 0,
                prefix: "cuckoo hash table:\t",
                suffix: "\n",
            },
        );
        Arc::new(logger)
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_info_table = self.log_info_table.read().unwrap();
        if let Some(log_info) = log_info_table.get(&log_type) {
            if priority <= log_info.priority {
                let message = format!("{}{}{}", log_info.prefix, format, log_info.suffix);
                println!("{}", message);
            }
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
    arr: HashMap<Hash, OpenEntry>,
}

impl OpenHashTable {
    pub fn new(initial_size: usize) -> Arc<RwLock<Self>> {
        let table = OpenHashTable {
            cur_size: 0,
            max_size: initial_size,
            arr: HashMap::with_capacity(initial_size),
        };
        Arc::new(RwLock::new(table))
    }

    fn query(&self, key: &str) -> Hash {
        hash(key)
    }

    pub fn insert(&mut self, key: String, data: String) {
        if self.cur_size as f32 > self.max_size as f32 * LOAD_FACTOR {
            self.resize();
        }

        let h = self.query(&key);

        match self.arr.entry(h) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(OpenEntry {
                    key: Some(key),
                    data: Some(data),
                });
                self.cur_size += 1;
            }
            std::collections::hash_map::Entry::Occupied(_) => {
                // Handle collision here
                panic!("Collision handling not implemented");
            }
        }
    }

    pub fn find(&self, key: &str) -> Option<&String> {
        let h = self.query(key);
        if let Some(entry) = self.arr.get(&h) {
            if entry.key.as_ref().unwrap() == key {
                return entry.data.as_ref();
            }
        }
        None
    }

    pub fn free_open_hash_table(&mut self) {
        // No-op in Rust
    }

    fn resize(&mut self) {
        let new_size = self.max_size * 2;
        let old_arr = self.arr.clone();
        self.arr.clear();
        self.max_size = new_size;

        for (key, data) in old_arr {
            self.insert(key.into(), data.into());
        }
    }
}
```