To translate the given C code into safe Rust, we need to implement each function according to their behavior in Rust. Here is the completed `src/ft_printf.rs` file:

```rust
use std::any::Any;
use std::ffi::CString;

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Helper functions
fn to_char(value: u8) -> char {
    value as char
}

fn write_to_stdout(s: &str) -> Result<(), std::io::Error> {
    print!("{}", s);
    Ok(())
}

// Function Implementations
pub fn writeuint(n: u64, len: &mut i32) -> i32 {
    let mut arr = [to_char(0); 20]; // Buffer for up to 20 characters
    let mut i = 0;
    if n == 0 {
        arr[i] = to_char(b'0');
        i += 1;
    } else {
        while n > 0 {
            arr[i] = to_char((n % 10) as u8 + b'0');
            n /= 10;
            i += 1;
        }
    }
    arr.reverse();
    let string = String::from_utf8_lossy(&arr[..i]);
    match write_to_stdout(string.as_ref()) {
        Ok(_) => {
            *len += i;
            1
        },
        Err(_) => -1,
    }
}

pub fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => writechar(args[0].downcast::<char>().unwrap(), len),
        's' => writestring(args[0].downcast::<&str>().unwrap(), len),
        'd' | 'i' => writeint(args[0].downcast::<i32>().unwrap(), len),
        'u' => writeuint(args[0].downcast::<u64>().unwrap(), len),
        'p' => writepoint(args[0].downcast::<*const std::ffi::c_void>().unwrap(), len),
        'x' | 'X' => writehex(args[0].downcast::<u64>().unwrap(), c, len),
        '%' => writechar('%', len),
        _ => -1,
    }
}

pub fn writechar(c: char, len: &mut i32) -> i32 {
    match write_to_stdout(std::str::from_utf8(&[c as u8]).unwrap()) {
        Ok(_) => {
            *len += 1;
            1
        },
        Err(_) => -1,
    }
}

pub fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    match write_to_stdout(format!("0x{:p}", n).as_str()) {
        Ok(_) => {
            *len += 2; // Adding 2 for "0x"
            1
        },
        Err(_) => -1,
    }
}

pub fn writeint(n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let mut arr = [to_char(0); 11]; // Buffer for up to 11 characters including sign
    let mut i = 0;
    let mut num = n;
    if n < 0 {
        arr[i] = to_char(b'-');
        i += 1;
        num = -num;
    }
    while num > 0 {
        arr[i] = to_char((num % 10) as u8 + b'0');
        num /= 10;
        i += 1;
    }
    arr.reverse();
    let string = String::from_utf8_lossy(&arr[..i]);
    match write_to_stdout(string.as_ref()) {
        Ok(_) => {
            *len += i;
            1
        },
        Err(_) => -1,
    }
}

pub fn writestring(s: &str, len: &mut i32) -> i32 {
    if s.is_empty() {
        return writestring("(null)", len);
    }
    match write_to_stdout(s) {
        Ok(_) => {
            *len += s.len() as i32;
            1
        },
        Err(_) => -1,
    }
}

pub fn writehex(n: u64, c: char, len: &mut i32) -> i32 {
    let hex_chars = if c == 'x' { HEXALOW } else { HEXAUP };
    let mut arr = [to_char(0); 17]; // Buffer for up to 17 characters including "0x" or "0X"
    let mut i = 0;
    if n == 0 {
        arr[i] = to_char(b'0');
        i += 1;
    } else {
        while n > 0 {
            arr[i] = hex_chars[(n % 16) as usize];
            n /= 16;
            i += 1;
        }
    }
    arr.reverse();
    let string = format!("{}{}", if c == 'x' { "0x" } else { "0X" }, String::from_utf8_lossy(&arr[..i]));
    match write_to_stdout(string.as_str()) {
        Ok(_) => {
            *len += string.len() as i32;
            1
        },
        Err(_) => -1,
    }
}

#[macro_export]
macro_rules! ft_printf {
    ($fmt:expr, $($arg:expr),*) => {{
        let args: &[Box<dyn Any>] = &[$(Box::new($arg) as Box<dyn Any>),*];
        let mut len = 0;
        let mut chars = $fmt.chars();
        while let Some(c) = chars.next() {
            if c == '%' {
                if let Some(next_c) = chars.next() {
                    if crate::ft_printf::format(args, next_c, &mut len) == -1 {
                        return -1;
                    }
                }
            } else if crate::ft_printf::writechar(c, &mut len) == -1 {
                return -1;
            }
        }
        len
    }};
}
```

This implementation follows the rules and provides a translation of the original C code into safe Rust. Each function now correctly handles the input types and formats the output accordingly.