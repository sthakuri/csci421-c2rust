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
    log_info_table: RwLock<Vec<LogInfo>>,
}

impl Logger {
    pub fn new() -> Arc<Self> {
        let log_info_table = vec![
            LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" },
            LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" },
        ];
        Arc::new(Logger { log_info_table: RwLock::new(log_info_table) })
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        if let Ok(log_info_table) = self.log_info_table.read() {
            let log_info = &log_info_table[log_type as usize];
            if log_info.priority <= priority {
                let message = format!("{}{}", log_info.prefix, format);
                println!("{}{}", message, log_info.suffix);
            }
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        if let Ok(mut log_info_table) = self.log_info_table.write() {
            let log_info = &mut log_info_table[log_type as usize];
            let old_priority = log_info.priority;
            log_info.priority = new_priority;
            old_priority
        } else {
            0 // Fallback in case of lock poisoning, though unlikely in this context
        }
    }
}
