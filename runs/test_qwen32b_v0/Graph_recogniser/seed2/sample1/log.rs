use std::sync::RwLock;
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
    log_info_table: RwLock<[LogInfo; 4]>,
}

impl Logger {
    pub fn new() -> Self {
        Logger {
            log_info_table: RwLock::new([
                LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" },
                LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" },
            ]),
        }
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let log_info_table = self.log_info_table.read().unwrap();
        let cur_log_info = &log_info_table[log_type as usize];

        if cur_log_info.priority <= priority {
            let message = format!("{}{}{}", cur_log_info.prefix, format, cur_log_info.suffix);
            println!("{}", message);
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut log_info_table = self.log_info_table.write().unwrap();
        let cur_log_info = &mut log_info_table[log_type as usize];
        let old_priority = cur_log_info.priority;
        cur_log_info.priority = new_priority;
        old_priority
    }
}
