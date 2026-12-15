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

    if let Some(dest_end) = dest.get_mut(..npad) {
        for _ in 0..npad {
            if let Some(&p) = padding.as_bytes().get(dest_len % padding_len) {
                dest_end[dest_len] = p;
                dest_len += 1;
            } else {
                unreachable!("Padding should always have at least one character");
            }
        }
    }

    if let Some(dest_end) = dest.get_mut(dest_len..) {
        for byte in str.as_bytes() {
            if let Some(dest_end) = dest_end.get_mut(0..1) {
                dest_end[0] = *byte;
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
// Import necessary modules
extern crate leftpad;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("usage: leftpad string length [padding]");
        return;
    }

    let str = &args[1];
    let min_len: usize = args[2].parse().expect("Invalid length");
    let padding = if args.len() == 4 { &args[3] } else { " " };

    let mut buf = vec![0; min_len];
    let buf_len = leftpad::leftpad(str, padding, min_len, &mut buf);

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
leftpad = { path = "../src" }
```