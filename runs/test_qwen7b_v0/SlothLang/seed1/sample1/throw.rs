pub fn math_err(msg: &str) {
    if !msg.is_empty() {
        eprintln!("[ERROR] {}]", msg);
    }
    panic!("Math error");
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!(
        "[ERROR] Invalid {} code: 0x{:02x}",
        type_,
        code
    );
    panic!("Operation error");
}
