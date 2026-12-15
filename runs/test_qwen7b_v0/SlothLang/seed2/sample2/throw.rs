use std::process;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}",
               if msg.is_empty() {
                   "Math error".to_string()
               } else {
                   format!("Math error: {}", msg)
               });

    process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] Invalid {} code: 0x{:02x}",
               type_,
               code);

    process::exit(1);
}
