Let's translate the C code into safe Rust, following the rules provided. We will implement each function and macro step by step, ensuring that the behavior matches the original C code.

### FILE: src/ft_printf.rs
```rust
use std::any::Any;
use std::fmt::Write;
use std::io::{self, stdout, Write as IoWrite};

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
    for &c in arr[..i].iter().rev() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

pub fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<char>()) {
                writechar(*arg, len)
            } else {
                -1
            }
        },
        's' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<&str>()) {
                writestring(*arg, len)
            } else {
                -1
            }
        },
        'd' | 'i' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<i32>()) {
                writeint(*arg, len)
            } else {
                -1
            }
        },
        'u' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
                writeuint(*arg, len)
            } else {
                -1
            }
        },
        'p' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<*const ()>()) {
                writepoint(*arg, len)
            } else {
                -1
            }
        },
        'x' | 'X' => {
            if let Some(arg) = args.get(0).and_then(|a| a.downcast_ref::<u64>()) {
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
    *len += 1;
    if let Err(_) = print!("{}", c) {
        return -1;
    }
    1
}

pub fn writepoint(n: *const (), len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    let nb = n as u64;
    if writestring("0x", len) == -1 {
        return -1;
    }
    if nb == 0 {
        return writechar('0', len);
    }
    let mut arr = [0; 32];
    let mut i = 0;
    let mut nb = nb;
    while nb > 0 {
        arr[i] = HEXALOW[(nb % 16) as usize];
        nb /= 16;
        i += 1;
    }
    for &c in arr[..i].iter().rev() {
        if writechar(c, len) == -1 {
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
    for &c in arr[..i].iter().rev() {
        if writechar(c, len) == -1 {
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
    for &c in arr[..i].iter().rev() {
        if writechar(c, len) == -1 {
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
        let mut index = 0;
        while let Some(c) = chars.next() {
            if c == '%' {
                if let Some(next_c) = chars.next() {
                    if crate::ft_printf::format(&args[index..], next_c, &mut len) == -1 {
                        return -1;
                    }
                    index += 1;
                }
            } else if crate::ft_printf::writechar(c, &mut len) == -1 {
                return -1;
            }
        }
        len
    }};
}
```

This Rust code mirrors the functionality of the provided C code. It uses Rust's type system and traits to handle variadic arguments and formatting, adhering to the constraints provided. The `ft_printf!` macro is designed to work similarly to the C `ft_printf` function, processing format strings and arguments.