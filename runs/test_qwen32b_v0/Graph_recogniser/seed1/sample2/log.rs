use std::fmt;
use std::sync::{Arc, RwLock};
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
    log_info_table: RwLock<Vec<LogInfo>>,
}

impl Logger {
    pub fn new() -> Logger {
        let log_info_table = vec![
            LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" },
        ];
        Logger {
            log_info_table: RwLock::new(log_info_table),
        }
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        check!(log_type as usize < HASH_TYPE_COUNT && priority <= 10);
        let log_info_table = self.log_info_table.read().unwrap();
        let cur_log_info = &log_info_table[log_type as usize];
        if cur_log_info.priority <= priority {
            println!("{}{}{}", cur_log_info.prefix, format, cur_log_info.suffix);
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        check!(log_type as usize < HASH_TYPE_COUNT);
        let mut log_info_table = self.log_info_table.write().unwrap();
        let cur_log_info = &mut log_info_table[log_type as usize];
        let old_priority = cur_log_info.priority;
        cur_log_info.priority = new_priority;
        old_priority
    }
}

const HASH_TYPE_COUNT: usize = 4;
