### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let padding_len = padding.len();

    // Determine how much padding is needed
    let npad = if str_len < min_len { min_len - str_len } else { 0 };

    // Calculate the total length of the resulting string
    let dest_len = str_len + npad;

    // If destination buffer is too small, return the required length
    if dest.len() < dest_len {
        return dest_len;
    }

    // Fill the buffer with padding
    let mut i = 0;
    while i < npad {
        dest[i] = padding[i % padding_len] as u8;
        i += 1;
    }

    // Copy the original string into the buffer
    dest[npad..].copy_from_slice(str.as_bytes());

    // Ensure the buffer is null-terminated
    dest[dest_len] = b'\0';

    // Return the total length of the output string
    dest_len
}

```

### FILE: src/bin/main.rs
```rust
use std::env;
use leftpad::leftpad;

fn main() {
    let args: Vec<String> = env::args().collect();
    let argc = args.len();

    if argc < 3 {
        eprintln!("usage: leftpad string length [padding]");
        return;
    }

    let padding = args.get(3).unwrap_or(&" ".to_string());
    let min_len = args[2].parse::<usize>().unwrap_or_else(|_| {
        eprintln!("invalid length");
        return;
    });

    let str_to_pad = &args[1];

    let mut buf = vec![0u8; min_len + str_to_pad.len()];
    let buf_len = leftpad(str_to_pad, padding, min_len, &mut buf);

    println!("{}", String::from_utf8_lossy(&buf[..buf_len]));
}
```

This translation maintains the functionality of the original C program in safe Rust. It uses standard library functions and avoids `unsafe` blocks. The `leftpad` function calculates the necessary padding and copies the strings accordingly, ensuring the buffer is null-terminated. The `main` function handles command-line arguments and prints the padded string.