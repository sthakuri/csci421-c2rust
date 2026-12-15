use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::fmt;
use crate::check::{check, debugin};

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
        let mut log_info_table = HashMap::new();
        log_info_table.insert(LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" });
        log_info_table.insert(LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" });
        log_info_table.insert(LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" });
        log_info_table.insert(LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" });

        Arc::new(Logger {
            log_info_table: RwLock::new(log_info_table),
        })
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_info_table = self.log_info_table.read().unwrap();
        if let Some(cur_log_info) = log_info_table.get(&log_type) {
            if cur_log_info.priority <= priority {
                let message = format!("{}", format);
                print!("{}{}", cur_log_info.prefix, message);
                print!("{}", cur_log_info.suffix);
            }
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut log_info_table = self.log_info_table.write().unwrap();
        let old_priority = log_info_table.get(&log_type).unwrap().priority;
        log_info_table.get_mut(&log_type).unwrap().priority = new_priority;
        old_priority
    }
}
