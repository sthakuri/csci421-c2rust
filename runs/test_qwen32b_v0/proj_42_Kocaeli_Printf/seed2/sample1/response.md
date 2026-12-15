To translate the given C code into safe, idiomatic Rust, we need to implement the functions in `src/ft_printf.rs` such that they behave exactly like their C counterparts. Here is the complete implementation:

### FILE: src/ft_printf.rs
```rust
use std::any::Any;
use std::ffi::c_void;
use std::io::{self, Write};

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Function Declarations
pub fn writeuint(n: u64, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let mut digits = Vec::new();
    let mut num = n;
    while num > 0 {
        digits.push(DECIMAL[(num % 10) as usize]);
        num /= 10;
    }
    for &digit in digits.iter().rev() {
        if writechar(digit, len) == -1 {
            return -1;
        }
    }
    1
}

pub fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<i32>()) {
                return writechar(*arg as u8 as char, len);
            }
        },
        's' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<&str>()) {
                return writestring(arg, len);
            }
        },
        'd' | 'i' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<i32>()) {
                return writeint(*arg, len);
            }
        },
        'u' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
                return writeuint(*arg, len);
            }
        },
        'p' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<*const c_void>()) {
                return writepoint(*arg, len);
            }
        },
        'x' | 'X' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
                return writehex(*arg, c, len);
            }
        },
        '%' => return writechar('%', len),
        _ => (),
    }
    -1
}

pub fn writechar(c: char, len: &mut i32) -> i32 {
    match io::stdout().write_all(&[c as u8]) {
        Ok(_) => {
            *len += 1;
            1
        },
        Err(_) => -1,
    }
}

pub fn writepoint(n: *const c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    if writestring("0x", len) == -1 {
        return -1;
    }
    let mut digits = Vec::new();
    let mut num = n as u64;
    if num == 0 {
        digits.push('0');
    } else {
        while num > 0 {
            digits.push(HEXALOW[(num % 16) as usize]);
            num /= 16;
        }
    }
    for &digit in digits.iter().rev() {
        if writechar(digit, len) == -1 {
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
    let mut digits = Vec::new();
    let mut num = n.abs() as u32;
    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
    }
    while num > 0 {
        digits.push(DECIMAL[(num % 10) as usize]);
        num /= 10;
    }
    for &digit in digits.iter().rev() {
        if writechar(digit, len) == -1 {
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
    let hex_chars = if c == 'x' { HEXALOW } else { HEXAUP };
    let mut digits = Vec::new();
    let mut num = n;
    while num > 0 {
        digits.push(hex_chars[(num % 16) as usize]);
        num /= 16;
    }
    for &digit in digits.iter().rev() {
        if writechar(digit, len) == -1 {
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

This Rust code mirrors the behavior of the provided C code, using idiomatic Rust constructs and ensuring safety without the use of `unsafe`. The `format` function uses pattern matching to handle different format specifiers, and each specific writer function handles its respective type conversion and output.