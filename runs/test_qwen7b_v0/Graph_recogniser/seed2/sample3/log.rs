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
