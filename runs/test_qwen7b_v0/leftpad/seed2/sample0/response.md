### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let padding_len = padding.len();
    let mut dest_len = 0;
    let mut npad = 0;

    if str_len < min_len {
        npad = min_len - str_len;
    }

    if let Some(dest_end) = dest.get_mut(npad..) {
        for _ in 0..npad {
            if let Some(&p) = padding.get(dest_len % padding_len) {
                dest_end[dest_len] = p;
                dest_len += 1;
            } else {
                unreachable!("Padding should always have at least one character");
            }
        }
        for byte in str.as_bytes() {
            if let Some(dest_end) = dest.get_mut(dest_len..) {
                dest_end[dest_len] = *byte;
                dest_len += 1;
            } else {
                break; // Stop writing once we reach the destination buffer's limit
            }
        }
    }

    dest_len
}
```

### FILE: src/bin/main.rs
```rust
use std::env;
use crate::leftpad;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 && args.len() != 4 {
        eprintln!("usage: leftpad string length [padding]");
        return;
    }

    let padding = args.get(3).unwrap_or(&" ".to_string());
    let min_len: usize = args[2].parse().expect("Invalid length");

    let input_str = &args[1];
    let mut buf = vec![0u8; min_len + input_str.len()];
    let buf_len = leftpad(input_str, padding, min_len, &mut buf);

    println!("{}", String::from_utf8_lossy(&buf[..buf_len]));
}
```

### FILE: Cargo.toml
```toml
[package]
name = "leftpad"
version = "0.1.0"
edition = "2018"

[dependencies]
```

This translation maintains the functionality of the original C program in safe Rust without using `unsafe`. The `leftpad` function pads a string to a specified minimum length using the given padding. The `main` function reads command-line arguments, calls the `leftpad` function, and prints the result.