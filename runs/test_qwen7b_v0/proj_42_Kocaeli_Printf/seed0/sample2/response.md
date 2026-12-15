### FILE: src/ft_printf.rs
```rust
use std::any::Any;

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Function Declarations
fn writeuint(n: u64, len: &mut i32) -> i32 {
    let mut arr = [0; 20];
    let mut i = 0;
    if n == 0 {
        return writechar('0', len);
    }
    while n > 0 {
        arr[i] = DECIMAL.chars().nth((n % 10) as usize).unwrap() as u8;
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

fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => writechar(*(args.get(0).unwrap().downcast_ref::<char>().unwrap()), len),
        's' => writestring(*(args.get(0).unwrap().downcast_ref::<&str>().unwrap()), len),
        'd' | 'i' => writeint(*(args.get(0).unwrap().downcast_ref::<i32>().unwrap()), len),
        'u' => writeuint(*(args.get(0).unwrap().downcast_ref::<u64>().unwrap()), len),
        'p' => writepoint(*(args.get(0).unwrap().downcast_ref::<*const std::ffi::c_void>().unwrap()), len),
        'x' | 'X' => writehex(*(args.get(0).unwrap().downcast_ref::<u64>().unwrap()), c, len),
        '%' => writechar('%', len),
        _ => -1,
    }
}

fn writechar(c: char, len: &mut i32) -> i32 {
    *len += 1;
    print!("{}", c);
    1
}

fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    if writestring("0x", len) == -1 {
        return -1;
    }
    let nb = n as u64;
    if nb == 0 {
        return writechar('0', len);
    }
    let mut arr = [0; 16];
    let mut i = 0;
    while nb > 0 {
        arr[i] = if c == 'x' {
            HEXALOW.chars().nth((nb % 16) as usize).unwrap() as u8
        } else {
            HEXAUP.chars().nth((nb % 16) as usize).unwrap() as u8
        };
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

fn writeint(n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    if n == i32::MIN {
        if writestring("-2147483648", len) == -1 {
            return -1;
        }
        return 1;
    }
    let mut arr = [0; 10];
    let mut i = 0;
    let mut num = if n < 0 { -n } else { n };
    while num > 0 {
        arr[i] = DECIMAL.chars().nth((num % 10) as usize).unwrap() as u8;
        num /= 10;
        i += 1;
    }
    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
    }
    for j in (0..i).rev() {
        if writechar(arr[j] as char, len) == -1 {
            return -1;
        }
    }
    1
}

fn writestring(s: &str, len: &mut i32) -> i32 {
    for c in s.chars() {
        if writechar(c, len) == -1 {
            return -1;
        }
    }
    1
}

fn writehex(n: u64, c: char, len: &mut i32) -> i32 {
    let mut arr = [0; 16];
    let mut i = 0;
    if n == 0 {
        arr[i] = '0' as u8;
        i += 1;
    } else {
        while n > 0 {
            arr[i] = if c == 'x' {
                HEXALOW.chars().nth((n % 16) as usize).unwrap() as u8
            } else {
                HEXAUP.chars().nth((n % 16) as usize).unwrap() as u8
            };
            n /= 16;
            i += 1;
        }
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