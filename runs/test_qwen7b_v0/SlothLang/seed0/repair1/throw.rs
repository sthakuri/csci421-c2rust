use std::io;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}: {}", msg, io::Error::last_os_error());
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
}
