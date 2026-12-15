pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] Invalid {} code: 0x{:02X}", type_, code);
    std::process::exit(1);
}
