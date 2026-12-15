To translate the C project into safe Rust, we need to implement each function according to its behavior in C. We'll also need to adjust the macro to correctly handle the variadic arguments and formatting logic. Here's the complete implementation:

### FILE: src/ft_printf.rs
```rust
use std::any::Any;
use std::fmt::Write;
use std::io::{self, Write as IoWrite};

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Helper function to write a character to stdout and update length
fn write_char_to_stdout(c: char, len: &mut i32) -> io::Result<()> {
    io::stdout().write_all(&[c as u8])?;
    *len += 1;
    Ok(())
}

// Function to write a single character
pub fn writechar(c: char, len: &mut i32) -> i32 {
    if write_char_to_stdout(c, len).is_err() {
        -1
    } else {
        1
    }
}

// Function to write a string
pub fn writestring(s: &str, len: &mut i32) -> i32 {
    for c in s.chars() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to write an integer
pub fn writeint(mut n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    if n == i32::MIN {
        return writestring("-2147483648", len);
    }
    let mut buffer = String::new();
    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
        n = -n;
    }
    while n > 0 {
        let digit = DECIMAL.chars().nth((n % 10) as usize).unwrap();
        buffer.push(digit);
        n /= 10;
    }
    for c in buffer.chars().rev() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to write an unsigned integer
pub fn writeuint(mut n: u64, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let mut buffer = String::new();
    while n > 0 {
        let digit = DECIMAL.chars().nth((n % 10) as usize).unwrap();
        buffer.push(digit);
        n /= 10;
    }
    for c in buffer.chars().rev() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to write a hexadecimal number
pub fn writehex(mut n: u64, c: char, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let hex = if c == 'x' { HEXALOW } else { HEXAUP };
    let mut buffer = String::new();
    while n > 0 {
        let digit = hex.chars().nth((n % 16) as usize).unwrap();
        buffer.push(digit);
        n /= 16;
    }
    for c in buffer.chars().rev() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to write a pointer
pub fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    if writestring("0x", len) == -1 {
        return -1;
    }
    writehex(n as u64, 'x', len)
}

// Function to format and print based on the format specifier
pub fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => {
            if let Some(&val) = args.get(0).and_then(|a| a.downcast_ref::<i32>()) {
                writechar(val as u8 as char, len)
            } else {
                -1
            }
        }
        's' => {
            if let Some(&val) = args.get(0).and_then(|a| a.downcast_ref::<String>()) {
                writestring(val, len)
            } else {
                -1
            }
        }
        'd' | 'i' => {
            if let Some(&val) = args.get(0).and_then(|a| a.downcast_ref::<i32>()) {
                writeint(val, len)
            } else {
                -1
            }
        }
        'u' => {
            if let Some(&val) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
                writeuint(val, len)
            } else {
                -1
            }
        }
        'p' => {
            if let Some(&val) = args.get(0).and_then(|a| a.downcast_ref::<*const std::ffi::c_void>()) {
                writepoint(val, len)
            } else {
                -1
            }
        }
        'x' | 'X' => {
            if let Some(&val) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
                writehex(val, c, len)
            } else {
                -1
            }
        }
        '%' => writechar('%', len),
        _ => -1,
    }
}

// Macro to simulate variadic arguments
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
                    let result = crate::ft_printf::format(&args[arg_index..], next_c, &mut len);
                    if result == -1 {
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

This Rust code replicates the behavior of the C project using only safe Rust. It handles different format specifiers and writes output to stdout, updating the length counter as it goes. The macro `ft_printf!` is designed to simulate the behavior of a variadic function by collecting arguments into a slice of trait objects (`Box<dyn Any>`) and passing them to the `format` function.