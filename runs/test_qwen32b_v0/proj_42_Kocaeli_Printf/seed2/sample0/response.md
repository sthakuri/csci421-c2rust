To translate the given C code into safe Rust, we need to implement each function according to its behavior in C. We will avoid using `unsafe` and adhere to the rules provided. Here is the completed Rust code for each file:

### FILE: src/ft_printf.rs
```rust
use std::any::Any;
use std::fmt::Write; // For writing to strings
use std::io::{self, Write as IoWrite}; // For writing to stdout

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Helper function to write a character to stdout
fn write_stdout_char(c: char) -> io::Result<()> {
    io::stdout().lock().write_all(&[c as u8])
}

// Function implementations
pub fn writeuint(n: u64, len: &mut i32) -> i32 {
    if n == 0 {
        if writechar('0', len) == -1 {
            return -1;
        }
    } else {
        let mut arr = [0u8; 20]; // Enough space for u64 max value in decimal
        let mut i = 0;
        let mut num = n;
        while num > 0 {
            arr[i] = DECIMAL.as_bytes()[num as usize % 10];
            num /= 10;
            i += 1;
        }
        for &byte in arr[..i].iter().rev() {
            if writechar(byte as char, len) == -1 {
                return -1;
            }
        }
    }
    1
}

pub fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => {
            if let Some(val) = args[0].downcast_ref::<i32>() {
                writechar(*val as u8 as char, len)
            } else {
                -1
            }
        }
        's' => {
            if let Some(val) = args[0].downcast_ref::<String>() {
                writestring(val, len)
            } else {
                -1
            }
        }
        'd' | 'i' => {
            if let Some(val) = args[0].downcast_ref::<i32>() {
                writeint(*val, len)
            } else {
                -1
            }
        }
        'u' => {
            if let Some(val) = args[0].downcast_ref::<u64>() {
                writeuint(*val, len)
            } else {
                -1
            }
        }
        'p' => {
            if let Some(val) = args[0].downcast_ref::<*const std::ffi::c_void>() {
                writepoint(*val, len)
            } else {
                -1
            }
        }
        'x' | 'X' => {
            if let Some(val) = args[0].downcast_ref::<u64>() {
                writehex(*val, c, len)
            } else {
                -1
            }
        }
        '%' => writechar('%', len),
        _ => -1,
    }
}

pub fn writechar(c: char, len: &mut i32) -> i32 {
    if write_stdout_char(c).is_err() {
        return -1;
    }
    *len += 1;
    1
}

pub fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    if writestring("0x", len) == -1 {
        return -1;
    }
    let mut arr = [0u8; 16]; // Enough space for pointer in hex
    let mut i = 0;
    let mut nb = n as u64;
    if nb == 0 {
        arr[i] = b'0';
        i += 1;
    } else {
        while nb > 0 {
            arr[i] = HEXALOW.as_bytes()[nb as usize % 16];
            nb /= 16;
            i += 1;
        }
    }
    for &byte in arr[..i].iter().rev() {
        if writechar(byte as char, len) == -1 {
            return -1;
        }
    }
    1
}

pub fn writeint(n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    if n == i32::MIN {
        return writestring("-2147483648", len);
    }
    let mut arr = [0u8; 11]; // Enough space for i32 min/max value in decimal
    let mut i = 0;
    let mut num = n.abs();
    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
    }
    while num > 0 {
        arr[i] = DECIMAL.as_bytes()[num as usize % 10];
        num /= 10;
        i += 1;
    }
    for &byte in arr[..i].iter().rev() {
        if writechar(byte as char, len) == -1 {
            return -1;
        }
    }
    1
}

pub fn writestring(s: &str, len: &mut i32) -> i32 {
    for c in s.chars() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

pub fn writehex(n: u64, c: char, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let mut arr = [0u8; 16]; // Enough space for u64 max value in hex
    let mut i = 0;
    let mut num = n;
    let hex = if c == 'x' { HEXALOW } else { HEXAUP };
    while num > 0 {
        arr[i] = hex.as_bytes()[num as usize % 16];
        num /= 16;
        i += 1;
    }
    for &byte in arr[..i].iter().rev() {
        if writechar(byte as char, len) == -1 {
            return -1;
        }
    }
    1
}

#[macro_export]
macro_rules! ft_printf {
    ($fmt:expr, $($arg:expr),*) => {{
        let args: &[Box<dyn Any>] = &[$(Box::new($arg) as Box<dyn Any>),*];
        let mut len = 0;
        let mut chars = $fmt.chars();
        let mut arg_index = 0;
        while let Some(c) = chars.next() {
            if c == '%' {
                if let Some(next_c) = chars.next() {
                    if crate::ft_printf::format(&args[arg_index..], next_c, &mut len) == -1 {
                        return -1;
                    }
                    arg_index += 1;
                }
            } else if crate::ft_printf::writechar(c, &mut len) == -1 {
                return -1;
            }
        }
        len
    }};
}
```

This Rust code provides a safe implementation of the `ft_printf` functionality from the C code. It uses standard library features to handle string and character output, and it avoids using `unsafe`. The macro `ft_printf!` is used to simulate variadic arguments by boxing each argument and passing them as a slice to the `format` function.