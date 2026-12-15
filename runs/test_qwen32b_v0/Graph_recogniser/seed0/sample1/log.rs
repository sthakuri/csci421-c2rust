use std::sync::Mutex;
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

lazy_static::lazy_static! {
    static ref LOG_INFO_TABLE: Mutex<HashMap<LogType, LogInfo>> = Mutex::new({
        let mut map = HashMap::new();
        map.insert(LogType::Log, LogInfo { priority: 0, prefix: "log log:\t", suffix: "\n" });
        map.insert(LogType::UnitTest, LogInfo { priority: 0, prefix: "unit testing:\t", suffix: "\n" });
        map.insert(LogType::OpenHash, LogInfo { priority: 0, prefix: "open hash table:\t", suffix: "\n" });
        map.insert(LogType::CuckooHash, LogInfo { priority: 0, prefix: "cuckoo hash table:\t", suffix: "\n" });
        map
    });
}

pub fn insert_log(log_type: LogType, priority: u8, format: fmt::Arguments) {
    let log_info_table = LOG_INFO_TABLE.lock().unwrap();
    let cur_log_info = log_info_table.get(&log_type).unwrap();

    if cur_log_info.priority <= priority {
        let message = format!("{}{:?}{}", cur_log_info.prefix, format, cur_log_info.suffix);
        println!("{}", message);
    }
}

pub fn change_log_priority(log_type: LogType, new_priority: u8) -> u8 {
    let mut log_info_table = LOG_INFO_TABLE.lock().unwrap();
    let cur_log_info = log_info_table.get_mut(&log_type).unwrap();
    let old_priority = cur_log_info.priority;
    cur_log_info.priority = new_priority;
    old_priority
}
