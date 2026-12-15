pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}:", msg);
    unsafe { libc::raise(libc::SIGFPE) };
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!(
        "[ERROR] invalid {} code: 0x{:02x}",
        type_,
        code
    );
    unsafe { libc::raise(libc::SIGILL) };
}
