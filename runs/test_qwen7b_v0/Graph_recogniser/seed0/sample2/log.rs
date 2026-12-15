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
        logger.insert_log(LogType::Log, 0, format!("Logger initialized"));
        Arc::new(logger)
    }
    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        if priority <= 10 {
            let mut info = self.log_info_table.write().unwrap();
            let cur_info = info.entry(log_type).or_insert(LogInfo {
                priority: 0,
                prefix: "",
                suffix: "",
            });
            if priority <= cur_info.priority {
                println!("{}{}{}", cur_info.prefix, format, cur_info.suffix);
            }
        }
    }
    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut info = self.log_info_table.write().unwrap();
        if let Some(cur_info) = info.get_mut(&log_type) {
            let old_priority = cur_info.priority;
            cur_info.priority = new_priority;
            old_priority
        } else {
            0
        }
    }
}
