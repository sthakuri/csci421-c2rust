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
