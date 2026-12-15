### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_bytes = str.as_bytes();
    let padding_bytes = padding.as_bytes();
    let str_len = str_bytes.len();
    let dest_len = dest.len();
    
    let mut npad = if str_len < min_len { min_len - str_len } else { 0 };
    let actual_pad_len = npad.min(dest_len);
    
    // Fill destination buffer with padding
    for i in 0..actual_pad_len {
        dest[i] = padding_bytes[i % padding_bytes.len()];
    }
    
    // Copy string into destination buffer
    let bytes_to_copy = str_len.min(dest_len - actual_pad_len);
    dest[actual_pad_len..actual_pad_len + bytes_to_copy].copy_from_slice(&str_bytes[..bytes_to_copy]);
    
    // Return the total length of the output string
    actual_pad_len + bytes_to_copy
}
```

### FILE: src/main.rs
```rust
use std::env;
use crate::leftpad;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("usage: leftpad string length [padding]");
        return;
    }

    let padding = if args.len() == 4 { &args[3] } else { " " };
    let min_len: usize = match args[2].parse() {
        Ok(val) => val,
        Err(_) => {
            eprintln!("leftpad: invalid length");
            return;
        }
    };

    let input_str = &args[1];
    let mut buf = vec![0u8; min_len];

    let len = leftpad(input_str, padding, min_len, &mut buf);
    println!("{}", String::from_utf8_lossy(&buf[..len]));
}
```

This Rust implementation follows the same logic as the original C code, ensuring that the string is padded to the desired length with the specified padding character(s), and handles edge cases such as invalid lengths and insufficient buffer space.