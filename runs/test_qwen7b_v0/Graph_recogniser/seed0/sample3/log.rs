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
        let logger = Self {
            log_info_table: RwLock::new(HashMap::new()),
        };

        logger.setup_default_logs();

        Arc::new(logger)
    }

    fn setup_default_logs(&self) {
        let mut table = self.log_info_table.write().unwrap();
        table.insert(LogType::Log, LogInfo {
            priority: 0,
            prefix: "log log:\t",
            suffix: "\n",
        });
        table.insert(LogType::UnitTest, LogInfo {
            priority: 0,
            prefix: "unit testing:\t",
            suffix: "\n",
        });
        table.insert(LogType::OpenHash, LogInfo {
            priority: 0,
            prefix: "open hash table:\t",
            suffix: "\n",
        });
        table.insert(LogType::CuckooHash, LogInfo {
            priority: 0,
            prefix: "cuckoo hash table:\t",
            suffix: "\n",
        });
    }

    pub fn insert_log(&self, log_type: LogType, priority: u8, format: fmt::Arguments) {
        let info = self.log_info_table.read().unwrap().get(&log_type);
        if let Some(info) = info {
            if info.priority <= priority {
                let message = format_args!(
                    "{}{}{}\n",
                    info.prefix,
                    format,
                    info.suffix
                );

                println!("{}", message);
            }
        }
    }

    pub fn change_log_priority(&self, log_type: LogType, new_priority: u8) -> u8 {
        let mut table = self.log_info_table.write().unwrap();
        if let Some(info) = table.get_mut(&log_type) {
            let old_priority = info.priority;
            info.priority = new_priority;
            old_priority
        } else {
            0
        }
    }
}
