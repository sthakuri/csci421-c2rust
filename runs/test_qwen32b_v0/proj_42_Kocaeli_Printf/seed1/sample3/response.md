To translate the C project into safe Rust, we need to implement each function in the `ft_printf.rs` file according to the behavior defined in the C code. We will also adjust the macro to correctly handle variadic arguments and formatting. Here is the full implementation:

### FILE: src/ft_printf.rs
```rust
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

// Function to write a single character and update the length counter
pub fn writechar(c: char, len: &mut i32) -> i32 {
    if write_char_to_stdout(c).is_err() {
        return -1;
    }
    *len += 1;
    1
}

// Function to write a string and update the length counter
pub fn writestring(s: &str, len: &mut i32) -> i32 {
    if s.is_empty() {
        if writestring("(null)", len) == -1 {
            return -1;
        }
    } else {
        for ch in s.chars() {
            if writechar(ch, len) == -1 {
                return -1;
            }
        }
    }
    1
}

// Function to write an integer and update the length counter
pub fn writeint(n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    if n == -2147483648 {
        return writestring("-2147483648", len);
    }
    let mut buffer = String::new();
    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
        write!(buffer, "{}", -n).unwrap();
    } else {
        write!(buffer, "{}", n).unwrap();
    }
    for ch in buffer.chars().rev() {
        if writechar(ch, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to write an unsigned integer and update the length counter
pub fn writeuint(n: u64, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let mut buffer = String::new();
    write!(buffer, "{}", n).unwrap();
    for ch in buffer.chars().rev() {
        if writechar(ch, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to write a hexadecimal number and update the length counter
pub fn writehex(n: u64, c: char, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let hex_chars = if c == 'x' { HEXALOW } else { HEXAUP };
    let mut buffer = String::new();
    let mut num = n;
    while num > 0 {
        write!(buffer, "{}", hex_chars[(num % 16) as usize]).unwrap();
        num /= 16;
    }
    for ch in buffer.chars().rev() {
        if writechar(ch, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to write a pointer and update the length counter
pub fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    if writestring("0x", len) == -1 {
        return -1;
    }
    let mut buffer = String::new();
    let mut num = n as u64;
    if num == 0 {
        return writechar('0', len);
    }
    while num > 0 {
        write!(buffer, "{}", HEXALOW[(num % 16) as usize]).unwrap();
        num /= 16;
    }
    for ch in buffer.chars().rev() {
        if writechar(ch, len) == -1 {
            return -1;
        }
    }
    1
}

// Function to format and write the arguments based on the format specifier
pub fn format(args: &[Box<dyn std::any::Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => {
            if let Some(&char_value) = args.first().and_then(|a| a.downcast_ref::<char>()) {
                writechar(char_value, len)
            } else {
                -1
            }
        },
        's' => {
            if let Some(&str_value) = args.first().and_then(|a| a.downcast_ref::<String>()) {
                writestring(&str_value, len)
            } else {
                -1
            }
        },
        'd' | 'i' => {
            if let Some(&int_value) = args.first().and_then(|a| a.downcast_ref::<i32>()) {
                writeint(int_value, len)
            } else {
                -1
            }
        },
        'u' => {
            if let Some(&uint_value) = args.first().and_then(|a| a.downcast_ref::<u64>()) {
                writeuint(uint_value, len)
            } else {
                -1
            }
        },
        'p' => {
            if let Some(&ptr_value) = args.first().and_then(|a| a.downcast_ref::<*const std::ffi::c_void>()) {
                writepoint(ptr_value, len)
            } else {
                -1
            }
        },
        'x' | 'X' => {
            if let Some(&uint_value) = args.first().and_then(|a| a.downcast_ref::<u64>()) {
                writehex(uint_value, c, len)
            } else {
                -1
            }
        },
        '%' => writechar('%', len),
        _ => -1,
    }
}

// Macro to handle printf-like functionality
#[macro_export]
macro_rules! ft_printf {
    ($fmt:expr, $($arg:expr),*) => {{
        let args: Vec<Box<dyn std::any::Any>> = vec![
            $(Box::new($arg)),*
        ];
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

This Rust code replicates the behavior of the provided C code. It uses the `std::fmt::Write` trait to format numbers and strings into a buffer before writing them to the console. The `ft_printf!` macro is used to handle format strings and variadic arguments, passing them to the appropriate formatting functions. The `LOCATION` constant is set to `2` as specified, and the macro handles null pointers and other edge cases as defined in the C code.