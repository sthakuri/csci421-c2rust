### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut dest_len = 0;
    let mut npad = 0;

    if str_len < min_len {
        npad = min_len - str_len;
    }

    if let Some(dest_end) = dest.get_mut(npad..) {
        let padding_bytes = padding.as_bytes();
        let mut padding_index = 0;

        while dest_len < npad {
            dest_dest_len = padding_bytes[padding_index];
            padding_index = (padding_index + 1) % padding_bytes.len();
        }

        let str_bytes = str.as_bytes();
        for byte in str_bytes.iter().take(dest_dest_len) {
            if let Some(dest_end) = dest.get_mut(dest_len..=dest_len) {
                dest_end[0] = *byte;
                dest_len += 1;
            }
        }

        if let Some(dest_end) = dest.get_mut(dest_len..=dest_len) {
            dest_end[0] = b'\0';
            dest_len += 1;
        }

        dest_len
    } else {
        str_len + npad
    }
}
```

### FILE: src/main.rs
```rust
// Importing necessary modules from the standard library
use std::env;

// Main function definition
fn main() {
    // Handling command-line arguments
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 && args.len() != 4 {
        eprintln!("usage: leftpad string length [padding]");
        return;
    }

    // Parsing command-line arguments
    let str_to_pad = &args[1];
    let min_len_str = &args[2];
    let padding = args.get(3).unwrap_or(&" ".to_string());

    // Converting length argument to usize
    let min_len = match min_len_str.parse::<usize>() {
        Ok(len) => len,
        Err(_) => {
            eprintln!("invalid length");
            return;
        }
    };

    // Buffer size calculation
    let dest_len = leftpad(str_to_pad, padding, min_len, vec![0; 0].as_mut_slice());
    let mut buffer = vec![0; dest_len];

    // Padding the string
    leftpad(str_to_pad, padding, min_len, buffer.as_mut_slice());

    // Printing the result
    println!("{}", String::from_utf8_lossy(&buffer));
}

// Importing the leftpad function from the leftpad module
extern crate leftpad;
use leftpad::leftpad;
```

These implementations should provide a translation of your C project into safe Rust. The Rust version maintains the behavior and structure of the original C code while adhering to Rust's safety guarantees and idioms.