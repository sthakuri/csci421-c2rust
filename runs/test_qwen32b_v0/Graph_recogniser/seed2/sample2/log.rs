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
    pub fn new() -> Self {
        let mut log_info_table = HashMap::new();
        log_info_table.insert(LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" });
        log_info_table.insert(LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" });
        log_info_table.insert(LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" });
        log_info_table.insert(LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" });

        Logger {
            log_info_table: RwLock::new(log_info_table),
        }
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        if let Ok(log_info_table) = self.log_info_table.read() {
            if let Some(cur_log_info) = log_info_table.get(&log_type) {
                if cur_log_info.priority <= priority {
                    let message = format!("{}{}{}", cur_log_info.prefix, format, cur_log_info.suffix);
                    println!("{}", message);
                }
            }
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        if let Ok(mut log_info_table) = self.log_info_table.write() {
            if let Some(cur_log_info) = log_info_table.get_mut(&log_type) {
                let old_priority = cur_log_info.priority;
                cur_log_info.priority = new_priority;
                old_priority
            } else {
                0
            }
        } else {
            0
        }
    }
}
