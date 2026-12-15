To translate the provided C code into safe Rust, we need to implement each function according to its behavior in C. We'll also handle variadic arguments using Rust's `std::fmt` module, which is more idiomatic for formatting tasks. However, since the original C code uses `va_list`, we will simulate this by passing a slice of boxed values representing the arguments.

Here's the completed Rust code:

### FILE: src/ft_printf.rs
```rust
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
        if writechar(arr[j], len) == -1 {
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
            if let Some(arg) = args.first().and_then(|a| a.downcast_ref::<*const ()>()) {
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
    if io::stdout().write_all(&[c as u8]).is_err() {
        return -1;
    }
    *len += 1;
    1
}

pub fn writepoint(n: *const (), len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    if writestring("0x", len) == -1 {
        return -1;
    }
    let mut arr = [0; 32];
    let mut i = 0;
    let mut nb = n as u64;
    if nb == 0 {
        arr[i] = '0';
        i += 1;
    } else {
        while nb > 0 {
            arr[i] = HEXALOW[(nb % 16) as usize];
            nb /= 16;
            i += 1;
        }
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
        if writechar(arr[j], len) == -1 {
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
        if writechar(arr[j], len) == -1 {
            return -1;
        }
    }
    1
}

#[macro_export]
macro_rules! ft_printf {
    ($fmt:expr, $($arg:expr),*) => {{
        let args: &[Box<dyn std::any::Any>] = &[$(Box::new($arg)),*];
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

This Rust code replicates the behavior of the provided C code while adhering to Rust's safety guarantees. The `format` function now takes a slice of `Box<dyn Any>` to simulate variadic arguments, and each function writes its output to `stdout` using Rust's `io` module. The macro `ft_printf!` is used to construct the argument list and call the appropriate functions.