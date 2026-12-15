use std::process;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    process::exit(1);
}
