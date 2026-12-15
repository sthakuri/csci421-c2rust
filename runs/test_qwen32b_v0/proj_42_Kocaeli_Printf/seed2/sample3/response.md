To translate the C project into safe Rust, we need to implement each function in `src/ft_printf.rs` to match the behavior of the corresponding C functions. Here is the full implementation:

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
    let mut arr = [0; 16];
    let mut i = 0;
    let mut n = n;
    while n > 0 {
        arr[i] = DECIMAL[(n % 10) as usize];
        n /= 10;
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
            if let Some(arg) = args.first().and_then(|a| a.downcast_ref::<i32>()) {
                writechar(*arg as u8 as char, len)
            } else {
                -1
            }
        },
        's' => {
            if let Some(arg) = args.first().and_then(|a| a.downcast_ref::<String>()) {
                writestring(arg, len)
            } else {
                -1
            }
        },
        'd' | 'i' => {
            if let Some(arg) = args.first().and_then(|a| a.downcast_ref::<i32>()) {
                writeint(*arg, len)
            } else {
                -1
            }
        },
        'u' => {
            if let Some(arg) = args.first().and_then(|a| a.downcast_ref::<u64>()) {
                writeuint(*arg, len)
            } else {
                -1
            }
        },
        'p' => {
            if let Some(arg) = args.first().and_then(|a| a.downcast_ref::<*const std::ffi::c_void>()) {
                writepoint(*arg, len)
            } else {
                -1
            }
        },
        'x' | 'X' => {
            if let Some(arg) = args.first().and_then(|a| a.downcast_ref::<u64>()) {
                writehex(*arg, c, len)
            } else {
                -1
            }
        },
        '%' => writechar('%', len),
        _ => -1,
    }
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
    let mut arr = [0; 32];
    let mut i = 0;
    let mut nb = n as u64;
    while nb > 0 {
        arr[i] = HEXALOW[(nb % 16) as usize];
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
    if n == i32::MIN {
        return writestring("-2147483648", len);
    }
    let mut arr = [0; 10];
    let mut i = 0;
    let mut n = n;
    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
        n = -n;
    }
    while n > 0 {
        arr[i] = DECIMAL[(n % 10) as usize];
        n /= 10;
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
    let mut arr = [0; 16];
    let mut i = 0;
    let mut n = n;
    while n > 0 {
        arr[i] = hex[(n % 16) as usize];
        n /= 16;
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
        let mut args_iter = args.iter();
        while let Some(c) = chars.next() {
            if c == '%' {
                if let Some(next_c) = chars.next() {
                    if crate::ft_printf::format(&args_iter.cloned().collect::<Vec<_>>(), next_c, &mut len) == -1 {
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

This Rust implementation closely follows the logic of the C code while ensuring safety and idiomatic Rust practices. The `format` function uses pattern matching to determine which specific formatting function to call, and each formatting function handles the conversion and output of different types. The `ft_printf` macro collects arguments and iterates over the format string, calling the appropriate functions as needed.