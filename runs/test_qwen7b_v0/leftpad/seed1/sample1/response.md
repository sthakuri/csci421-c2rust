### FILE: src/main.rs
```rust
use std::env;
use leftpad::{self, leftpad};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("usage: leftpad string length [padding]");
        return;
    }

    let str = &args[1];
    let min_len: usize = args[2].parse().expect("invalid length");
    let padding = args.get(3).unwrap_or(&" ".to_string());

    let mut buffer = vec![0u8; min_len];
    let result_length = leftpad(str, padding, min_len, &mut buffer);

    // Convert the buffer back to a UTF-8 string
    let padded_str = String::from_utf8_lossy(&buffer[..result_length]);
    println!("{}", padded_str);
}
```

### FILE: src/leftpad.rs
```rust
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_bytes = str.as_bytes();
    let padding_bytes = padding.as_bytes();
    let str_len = str_bytes.len();
    let padding_len = padding_bytes.len();
    let mut dest_len = 0;

    if str_len >= min_len {
        return str_len;
    }

    let npad = min_len - str_len;

    if dest.is_empty() {
        return str_len + npad;
    }

    while dest_len < npad && dest_len < dest.len() {
        dest[dest_len] = padding_bytes[dest_len % padding_len];
        dest_len += 1;
    }

    for byte in str_bytes.iter().take(min_len - npad) {
        if dest_len < dest.len() {
            dest[dest_len] = *byte;
            dest_len += 1;
        }
    }

    dest[dest_len] = b'\0';
    dest_len
}
```

This translation preserves the functionality of the original C code in Rust. The `leftpad` function now takes a mutable slice `dest` instead of allocating memory dynamically. The main function reads command-line arguments and calls `leftpad`, then prints the resulting padded string.