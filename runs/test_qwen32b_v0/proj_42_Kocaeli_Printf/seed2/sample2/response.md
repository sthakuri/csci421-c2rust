To translate the given C project into safe Rust, we need to implement each function in the `ft_printf.rs` file according to the logic in the C code. We'll avoid using `unsafe` and rely solely on the Rust standard library. Here's the completed Rust code:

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
    let mut num = n;
    while num > 0 {
        arr[i] = DECIMAL[(num % 10) as usize];
        num /= 10;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j], len) == -1 {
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
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<String>()) {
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
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<*const u8>()) {
                return writepoint(*arg as *const std::ffi::c_void, len);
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
    *len += 1;
    match io::stdout().write_all(&[c as u8]) {
        Ok(_) => 1,
        Err(_) => -1,
    }
}

pub fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    let mut arr = [0; 32];
    let mut i = 0;
    let mut nb = n as usize;
    if writestring("0x", len) == -1 {
        return -1;
    }
    if nb == 0 {
        return writechar('0', len);
    }
    while nb > 0 {
        arr[i] = HEXALOW[(nb % 16) as usize];
        nb /= 16;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j], len) == -1 {
            return -1;
        }
    }
    1
}

pub fn writeint(n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    if n == -2147483648 {
        return writestring("-2147483648", len);
    }
    let mut arr = [0; 10];
    let mut i = 0;
    let mut num = if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
        -(n as i64) as u64 // Cast to i64 to handle -2147483648 correctly
    } else {
        n as u64
    };
    while num > 0 {
        arr[i] = DECIMAL[(num % 10) as usize];
        num /= 10;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j], len) == -1 {
            return -1;
        }
    }
    1
}

pub fn writestring(s: &str, len: &mut i32) -> i32 {
    let str_to_write = if s.is_empty() { "(null)" } else { s };
    for c in str_to_write.chars() {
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
    let mut arr = [0; 16];
    let mut i = 0;
    let mut num = n;
    let hex = if c == 'x' { HEXALOW } else { HEXAUP };
    while num > 0 {
        arr[i] = hex[(num % 16) as usize];
        num /= 16;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j], len) == -1 {
            return -1;
        }
    }
    1
}

#[macro_export]
macro_rules! ft_printf {
    ($fmt:expr, $($arg:expr),*) => {{
        let args: Vec<Box<dyn Any>> = vec![$(Box::new($arg)),*];
        let mut len = 0;
        let mut chars = $fmt.chars();
        let mut args_iter = args.iter();
        while let Some(c) = chars.next() {
            if c == '%' {
                if let Some(next_c) = chars.next() {
                    if crate::ft_printf::format(&args_iter.as_slice(), next_c, &mut len) == -1 {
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

This Rust code mirrors the behavior of the original C code while adhering to Rust's safety guarantees and idioms. Each function is implemented to handle different types of format specifiers and edge cases as in the C version. The `ft_printf` macro constructs a vector of arguments and processes the format string accordingly.