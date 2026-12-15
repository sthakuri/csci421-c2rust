### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let dest_len = dest.len();
    
    // Determine the number of padding characters needed
    let npad = if str_len >= min_len { 0 } else { min_len - str_len };
    
    // If no destination buffer is provided or it's too small, return the required length
    if dest.is_empty() || dest_len <= npad {
        return str_len + npad;
    }
    
    // Fill the destination buffer with padding
    let mut i = 0;
    for j in 0..npad {
        if j < dest_len - 1 {
            dest[j] = padding.get(i % padding.len()).cloned().unwrap_or(b' ');
            i += 1;
        }
    }
    dest[npad] = b'\0'; // Null terminate the string
    
    // Copy the input string to the destination buffer
    let start_index = npad;
    let end_index = start_index + str_len.min(dest_len - start_index - 1);
    dest[start_index..end_index].copy_from_slice(&str.as_bytes()[..str_len.min(dest_len - start_index - 1)]);
    
    // Return the total length of the resulting string
    npad + str_len
}
```

### FILE: src/main.rs
```rust
// Import necessary modules
use std::env;
use leftpad::{leftpad, LEFTPAD_VERSION};

fn main() {
    // Get command-line arguments
    let args: Vec<String> = env::args().collect();
    let argc = args.len();

    // Check for correct number of arguments
    if argc != 3 && argc != 4 {
        eprintln!("usage: leftpad string length [padding]");
        return;
    }

    // Parse the length argument
    let min_len: usize = match args[2].parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("leftpad: invalid length");
            return;
        }
    };

    // Get the padding string
    let padding = if argc == 4 {
        &args[3]
    } else {
        " "
    };

    // Prepare the input string
    let input_str = &args[1];

    // Calculate the required buffer size
    let buf_len = leftpad(input_str, padding, min_len, &mut []);

    // Allocate the buffer
    let mut buf = vec![0u8; buf_len];

    // Perform the padding
    let actual_len = leftpad(input_str, padding, min_len, &mut buf);

    // Print the result
    println!("{}", String::from_utf8_lossy(&buf[..actual_len]));
}
```

### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let dest_len = dest.len();
    
    // Determine the number of padding characters needed
    let npad = if str_len >= min_len { 0 } else { min_len - str_len };
    
    // If no destination buffer is provided or it's too small, return the required length
    if dest.is_empty() || dest_len <= npad {
        return str_len + npad;
    }
    
    // Fill the destination buffer with padding
    let mut i = 0;
    for j in 0..npad {
        if j < dest_len - 1 {
            dest[j] = padding.get(i % padding.len()).cloned().unwrap_or(b' ');
            i += 1;
        }
    }
    dest[npad] = b'\0'; // Null terminate the string
    
    // Copy the input string to the destination buffer
    let start_index = npad;
    let end_index = start_index + str_len.min(dest_len - start_index - 1);
    dest[start_index..end_index].copy_from_slice(&str.as_bytes()[..str_len.min(dest_len - start_index - 1)]);
    
    // Return the total length of the resulting string
    npad + str_len
}
```

This translation maintains the behavior of the original C code in Rust, adhering to all the specified rules. It uses Rust's standard library and avoids any unsafe code.