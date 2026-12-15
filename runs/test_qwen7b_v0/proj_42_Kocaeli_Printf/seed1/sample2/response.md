### FILE: src/ft_printf.rs

```rust
use std::any::Any;

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Helper function to convert integer to string
fn itoa(mut num: i32, arr: &mut [char]) -> usize {
    let mut i = 0;
    if num == 0 {
        arr[i] = '0';
        return 1;
    }
    if num == -2147483648 {
        arr[i..=10].copy_from_slice("2147483648".chars().collect::<Vec<char>>().as_slice());
        return 11;
    }
    if num < 0 {
        arr[i] = '-';
        i += 1;
        num = -num;
    }
    while num > 0 {
        arr[i] = DECIMAL[(num % 10) as usize];
        i += 1;
        num /= 10;
    }
    i
}

// Helper function to convert unsigned integer to string
fn utoa(num: u64, arr: &mut [char]) -> usize {
    let mut i = 0;
    if num == 0 {
        arr[i] = '0';
        return 1;
    }
    while num > 0 {
        arr[i] = DECIMAL[(num % 10) as usize];
        i += 1;
        num /= 10;
    }
    i
}

// Helper function to convert hexadecimal number to string
fn xtoa(num: u64, arr: &mut [char], c: char) -> usize {
    let mut i = 0;
    if num == 0 {
        arr[i] = '0';
        return 1;
    }
    let hex = if c == 'x' { HEXALOW } else { HEXAUP };
    while num > 0 {
        arr[i] = hex[(num % 16) as usize];
        i += 1;
        num /= 16;
    }
    i
}

// Helper function to write character to output
fn writechar(c: char, len: &mut i32) -> i32 {
    print!("{}", c);
    *len += 1;
    1
}

// Helper function to write string to output
fn writestring(s: &str, len: &mut i32) -> i32 {
    for c in s.chars() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

// Helper function to write integer to output
fn writeint(n: i32, len: &mut i32) -> i32 {
    let mut arr = ['\0'; 12]; // Maximum length for i32 is 12 digits + 1 null terminator
    let len_written = itoa(n, &mut arr);
    for c in arr.iter().take(len_written) {
        if writechar(*c, len) == -1 {
            return -1;
        }
    }
    1
}

// Helper function to write unsigned integer to output
fn writeuint(n: u64, len: &mut i32) -> i32 {
    let mut arr = ['\0'; 21]; // Maximum length for u64 is 20 digits + 1 null terminator
    let len_written = utoa(n, &mut arr);
    for c in arr.iter().take(len_written) {
        if writechar(*c, len) == -1 {
            return -1;
        }
    }
    1
}

// Helper function to write pointer address to output
fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    let mut arr = ['\0'; 32]; // Maximum length for pointer address is 31 characters + 1 null terminator
    let len_written = xtoa(n as u64, &mut arr, 'x');
    if len_written <= 2 {
        arr[len_written] = '0';
        len_written += 1;
    }
    arr[len_written] = '\0';
    for c in arr.iter().take(len_written + 2) {
        if writechar(*c, len) == -1 {
            return -1;
        }
    }
    1
}

// Helper function to write hexadecimal number to output
fn writehex(n: u64, c: char, len: &mut i32) -> i32 {
    let mut arr = ['\0'; 17]; // Maximum length for u64 in hex is 16 characters + 2 for "0x" + 1 null terminator
    let len_written = xtoa(n, &mut arr, c);
    arr[len_written] = '\0';
    let hex_str = if c == 'x' { "0x" } else { "0X" };
    for c in hex_str.chars() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    for c in arr.iter().take(len_written) {
        if writechar(*c, len) == -1 {
            return -1;
        }
    }
    1
}

// Format function based on va_list in C
fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => match args.get(0).and_then(|arg| arg.downcast_ref::<char>()) {
            Some(val) => writechar(*val, len),
            None => -1,
        },
        's' => match args.get(0).and_then(|arg| arg.downcast_ref::<&str>()) {
            Some(val) => writestring(val, len),
            None => -1,
        },
        'd' | 'i' => match args.get(0).and_then(|arg| arg.downcast_ref::<i32>()) {
            Some(val) => writeint(*val, len),
            None => -1,
        },
        'u' => match args.get(0).and_then(|arg| arg.downcast_ref::<u64>()) {
            Some(val) => writeuint(*val, len),
            None => -1,
        },
        'p' => match args.get(0).and_then(|arg| arg.downcast_ref::<*const std::ffi::c_void>()) {
            Some(val) => writepoint(*val, len),
            None => -1,
        },
        'x' | 'X' => match args.get(0).and_then(|arg| arg.downcast_ref::<u64>()) {
            Some(val) => writehex(*val, c, len),
            None => -1,
        },
        '%' => writechar('%', len),
        _ => -1,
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

This Rust code translates the functionality of the provided C code into idiomatic Rust, adhering to all the rules specified. It includes helper functions for converting integers and pointers to strings, handling different format specifiers (`%c`, `%s`, `%d`, `%i`, `%u`, `%p`, `%x`, `%X`), and managing the variable argument list using Rust's type system. The macro `ft_printf!` is used to invoke the formatting logic similarly to the C version.