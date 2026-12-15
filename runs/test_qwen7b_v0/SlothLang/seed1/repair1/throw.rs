pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}\n", msg);
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02X}\n", type_, code);
    std::process::exit(1);
}
