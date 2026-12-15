### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut dest_len = 0;
    let mut npad = 0;

    // Determine the padding string to use
    let padding = if padding.is_empty() { " " } else { padding };

    // Calculate the number of padding characters needed
    if str_len < min_len {
        npad = min_len - str_len;
    }

    // Write padding characters to the destination buffer
    let mut i = 0;
    while dest_len < npad && dest_len < dest.len() - 1 {
        if i >= padding.len() {
            i = 0;
        }
        dest[dest_len] = padding.as_bytes()[i];
        dest_len += 1;
        i += 1;
    }

    // Write the original string to the destination buffer
    for byte in str.as_bytes() {
        if dest_len >= dest.len() - 1 {
            break;
        }
        dest[dest_len] = *byte;
        dest_len += 1;
    }

    // Null-terminate the destination string
    if dest_len < dest.len() {
        dest[dest_len] = b'\0';
    }

    // Return the length of the output string
    dest_len
}
```

This Rust implementation mirrors the behavior of the C `leftpad` function, handling the string padding logic and ensuring the destination buffer is properly null-terminated. It avoids using `unsafe` and adheres strictly to the given interface.