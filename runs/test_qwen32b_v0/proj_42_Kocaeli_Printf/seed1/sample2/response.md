To translate the provided C code into safe Rust, we need to implement the functions declared in `ft_printf.rs`. We will ensure that the behavior matches the C code as closely as possible without using `unsafe` code. Here is the completed Rust code:

### FILE: src/ft_printf.rs
```rust
use std::any::Any;
use std::fmt::Write;

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Helper function to write a single character to stdout
fn write_char_to_stdout(c: char) -> std::io::Result<()> {
    print!("{}", c);
    Ok(())
}

// Function Definitions
pub fn writeuint(n: u64, len: &mut i32) -> i32 {
    if n == 0 {
        if writechar('0', len) == -1 {
            return -1;
        }
        return 1;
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
            if let Some(val) = args.first().and_then(|a| a.downcast_ref::<i32>()) {
                return writechar(*val as u8 as char, len);
            }
        }
        's' => {
            if let Some(val) = args.first().and_then(|a| a.downcast_ref::<String>()) {
                return writestring(val, len);
            }
        }
        'd' | 'i' => {
            if let Some(val) = args.first().and_then(|a| a.downcast_ref::<i32>()) {
                return writeint(*val, len);
            }
        }
        'u' => {
            if let Some(val) = args.first().and_then(|a| a.downcast_ref::<u64>()) {
                return writeuint(*val, len);
            }
        }
        'p' => {
            if let Some(val) = args.first().and_then(|a| a.downcast_ref::<*const std::ffi::c_void>()) {
                return writepoint(*val, len);
            }
        }
        'x' | 'X' => {
            if let Some(val) = args.first().and_then(|a| a.downcast_ref::<u64>()) {
                return writehex(*val, c, len);
            }
        }
        '%' => {
            return writechar('%', len);
        }
        _ => {}
    }
    -1
}

pub fn writechar(c: char, len: &mut i32) -> i32 {
    if write_char_to_stdout(c).is_err() {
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

    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
    }

    let mut arr = [0; 10];
    let mut i = 0;
    let mut num = n.abs() as u64;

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

### Explanation:
- **Constants**: Directly translated from C to Rust.
- **`writeuint`**: Converts the number to a string and writes it character by character.
- **`format`**: Dispatches the format specifier to the appropriate function. It uses `downcast_ref` to extract the correct type from the `Box<dyn Any>`.
- **`writechar`**: Writes a single character to stdout and updates the length.
- **`writepoint`**: Handles pointer formatting, including the special case for null pointers.
- **`writeint`**: Converts an integer to a string and writes it, handling negative numbers and the special case for the smallest negative integer.
- **`writestring`**: Iterates over the string and writes each character.
- **`writehex`**: Converts a number to a hexadecimal string and writes it.
- **`ft_printf!`**: A macro that processes the format string and arguments, calling the appropriate functions based on the format specifiers.

This Rust code should behave identically to the provided C code.