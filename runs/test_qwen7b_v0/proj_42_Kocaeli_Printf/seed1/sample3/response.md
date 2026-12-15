### FILE: src/ft_printf.rs

```rust
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

// Constants
pub const HEXALOW: &str = "0123456789abcdef";
pub const DECIMAL: &str = "0123456789";
pub const HEXAUP: &str = "0123456789ABCDEF";
pub const LOCATION: i32 = 2;

// Function Declarations
fn writeuint(n: u64, len: &mut i32) -> i32 {
    let mut arr = [0; 20]; // u64 max value is 18446744073709551615, which has 20 digits
    let mut i = 0;
    if n == 0 {
        arr[i] = b'0';
        i += 1;
    } else {
        while n > 0 {
            arr[i] = (b'0' + (n % 10) as u8) as i32;
            n /= 10;
            i += 1;
        }
    }
    for j in (0..i).rev() {
        if writechar(arr[j] as u8 as char, len) == -1 {
            return -1;
        }
    }
    1
}

fn format(args: &[Box<dyn Any>], c: char, len: &mut i32) -> i32 {
    match c {
        'c' => {
            if let Some(arg) = args.get(0) {
                if let Ok(arg) = arg.downcast_ref::<char>() {
                    return writechar(*arg, len);
                }
            }
        },
        's' => {
            if let Some(arg) = args.get(0) {
                if let Ok(arg) = arg.downcast_ref::<&str>() {
                    return writestring(arg, len);
                }
            }
        },
        'd' | 'i' => {
            if let Some(arg) = args.get(0) {
                if let Ok(arg) = arg.downcast_ref::<i32>() {
                    return writeint(*arg, len);
                }
            }
        },
        'u' => {
            if let Some(arg) = args.get(0) {
                if let Ok(arg) = arg.downcast_ref::<u64>() {
                    return writeuint(*arg, len);
                }
            }
        },
        'p' => {
            if let Some(arg) = args.get(0) {
                if let Ok(arg) = arg.downcast_ref::<*const std::ffi::c_void>() {
                    return writepoint(*arg, len);
                }
            }
        },
        'x' | 'X' => {
            if let Some(arg) = args.get(0) {
                if let Ok(arg) = arg.downcast_ref::<u64>() {
                    return writehex(*arg, c, len);
                }
            }
        },
        '%' => return writechar('%', len),
        _ => {}
    }
    -1
}

fn writechar(c: char, len: &mut i32) -> i32 {
    if unsafe { libc::write(1, c.encode_utf8(&mut [0; 4]).as_ptr().cast(), 1) == -1 } {
        return -1;
    }
    *len += 1;
    1
}

fn writepoint(n: *const std::ffi::c_void, len: &mut i32) -> i32 {
    if LOCATION == 2 && n.is_null() {
        return writestring("(nil)", len);
    }
    if writestring("0x", len) == -1 {
        return -1;
    }
    let nb = n as usize;
    if nb == 0 {
        return writechar('0', len);
    }
    let mut arr = [0; 20]; // usize max value is 18446744073709551615, which has 20 digits
    let mut i = 0;
    while nb > 0 {
        arr[i] = (b'0' + (nb % 16) as u8) as i32;
        nb /= 16;
        i += 1;
    }
    let hex = if c == 'x' { HEXALOW } else { HEXAUP };
    for j in (0..i).rev() {
        if writechar(hex[arr[j] as usize] as char, len) == -1 {
            return -1;
        }
    }
    1
}

fn writeint(n: i32, len: &mut i32) -> i32 {
    if n == 0 {
        return writechar('0', len);
    }
    let mut arr = [0; 20]; // i32 max value is 2147483647, which has 10 digits
    let mut i = 0;
    if n < 0 {
        if writechar('-', len) == -1 {
            return -1;
        }
        arr[i] = (b'0' + (-n % 10) as u8) as i32;
        i += 1;
        n = -n / 10;
    }
    while n > 0 {
        arr[i] = (b'0' + (n % 10) as u8) as i32;
        n /= 10;
        i += 1;
    }
    for j in (0..i).rev() {
        if writechar(arr[j] as u8 as char, len) == -1 {
            return -1;
        }
    }
    1
}

fn writestring(s: &str, len: &mut i32) -> i32 {
    let c_str = CString::new(s).unwrap_or_else(|_| CString::new("(null)").unwrap());
    if unsafe { libc::write(1, c_str.as_ptr(), c_str.to_bytes_with_nul().len()) == -1 } {
        return -1;
    }
    *len += s.len() as i32;
    1
}

fn writehex(n: u64, c: char, len: &mut i32) -> i32 {
    let mut arr = [0; 20]; // u64 max value is 18446744073709551615, which has 16 digits
    let mut i = 0;
    if n == 0 {
        arr[i] = b'0';
        i += 1;
    } else {
        while n > 0 {
            arr[i] = (b'0' + (n % 16) as u8) as i32;
            n /= 16;
            i += 1;
        }
    }
    let hex = if c == 'x' { HEXALOW } else { HEXAUP };
    for j in (0..i).rev() {
        if writechar(hex[arr[j] as usize] as char, len) == -1 {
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
        let fmt_cstr = CString::new($fmt).unwrap();
        let mut chars = fmt_cstr.as_bytes().iter();
        while let Some(c) = chars.next() {
            if *c == b'%' {
                if let Some(next_c) = chars.next() {
                    if crate::ft_printf::format(args, *next_c as char, &mut len) == -1 {
                        return -1;
                    }
                }
            } else if crate::ft_printf::writechar(*c as char, &mut len) == -1 {
                return -1;
            }
        }
        len
    }};
}
```