use std::process;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    process::exit(136); // SIGFPE in Unix-like systems is typically 8, but Rust doesn't allow us to raise signals directly, so we exit with a code that indicates a math error.
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    process::exit(132); // SIGILL in Unix-like systems is typically 4, but Rust doesn't allow us to raise signals directly, so we exit with a code that indicates an illegal instruction.
}
