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
    log_info_table: [LogInfo; 4],
}

impl Logger {
    pub fn new() -> Self {
        Logger {
            log_info_table: [
                LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" },
            ],
        }
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_info = &self.log_info_table[log_type as usize];
        if log_info.priority <= priority {
            println!("{}{}{}", log_info.prefix, format, log_info.suffix);
        }
    }

    pub fn change_log_priority(&mut self, log_type: LogType, new_priority: u8) -> u8 {
        let old_priority = self.log_info_table[log_type as usize].priority;
        self.log_info_table[log_type as usize].priority = new_priority;
        old_priority
    }
}
