Let's translate the C code into Rust while adhering to the rules you've set. We'll implement each function step by step and ensure the behavior matches the original C code.

### FILE: src/ft_printf.rs
```rust
use std::any::Any;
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
    let mut arr = [0u8; 16];
    let mut i = 0;
    let mut num = n;
    while num > 0 {
        arr[i] = DECIMAL.as_bytes()[num as usize % 10];
        num /= 10;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j] as char, len) == -1 {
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
        }
        's' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<&str>()) {
                return writestring(arg, len);
            }
        }
        'd' | 'i' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<i32>()) {
                return writeint(*arg, len);
            }
        }
        'u' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
                return writeuint(*arg, len);
            }
        }
        'p' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<*const std::ffi::c_void>()) {
                return writepoint(*arg, len);
            }
        }
        'x' | 'X' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
                return writehex(*arg, c, len);
            }
        }
        '%' => return writechar('%', len),
        _ => {}
    }
    -1
}

pub fn writechar(c: char, len: &mut i32) -> i32 {
    if io::stdout().write_all(c.to_string().as_bytes()).is_err() {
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
    if n.is_null() {
        return writechar('0', len);
    }
    let mut arr = [0u8; 32];
    let mut i = 0;
    let mut nb = n as u64;
    while nb > 0 {
        arr[i] = HEXALOW.as_bytes()[nb as usize % 16];
        nb /= 16;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j] as char, len) == -1 {
            return -1;
        }
    }
    1
}

pub fn writeint(n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    if n == std::i32::MIN {
        return writestring("-2147483648", len);
    }
    let mut arr = [0u8; 10];
    let mut i = 0;
    let mut num = if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
        -n as u32
    } else {
        n as u32
    };
    while num > 0 {
        arr[i] = DECIMAL.as_bytes()[num as usize % 10];
        num /= 10;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j] as char, len) == -1 {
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
    let hex = if c == 'x' { HEXALOW } else { HEXAUP };
    let mut arr = [0u8; 16];
    let mut i = 0;
    let mut num = n;
    while num > 0 {
        arr[i] = hex.as_bytes()[num as usize % 16];
        num /= 16;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j] as char, len) == -1 {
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

This Rust code implements the functionality of the provided C code while adhering to the constraints you've set. Each function is implemented to mimic the behavior of its C counterpart, and the macro `ft_printf!` is used to handle the variadic arguments and format string parsing.