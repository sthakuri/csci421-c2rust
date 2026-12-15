use std::fmt;
use lazy_static::lazy_static;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogType {
    Log = 0,
    UnitTest = 1,
    OpenHash = 2,
    CuckooHash = 3,
}

struct LogInfo {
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
        let log_type_index = log_type as usize;
        if self.log_info_table[log_type_index].priority <= priority {
            let message = format!("{}{}{}", self.log_info_table[log_type_index].prefix, format, self.log_info_table[log_type_index].suffix);
            println!("{}", message);
        }
    }

    pub fn change_log_priority(&mut self, log_type: LogType, new_priority: u8) -> u8 {
        let log_type_index = log_type as usize;
        let old_priority = self.log_info_table[log_type_index].priority;
        self.log_info_table[log_type_index].priority = new_priority;
        old_priority
    }
}

lazy_static! {
    static ref LOGGER: Logger = Logger::new();
}

pub fn insert_log(log_type: LogType, priority: u8, message: String) {
    LOGGER.insert_log(log_type, priority, format_args!("{}", message));
}
