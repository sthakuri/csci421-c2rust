use std::io;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}.", msg);
    io::stderr().flush().unwrap();
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] Invalid {} code: 0x{:02x}", type_, code);
    io::stderr().flush().unwrap();
    std::process::exit(1);
}
