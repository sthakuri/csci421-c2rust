### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut dest_len = 0;
    let mut pad_index = 0;

    // Determine the padding to use
    let padding = if padding.is_empty() { " " } else { padding };

    // Calculate the number of padding characters needed
    let mut npad = if str_len < min_len { min_len - str_len } else { 0 };

    // Write padding characters to the destination buffer
    while dest_len < npad && dest_len < dest.len() - 1 {
        let pad_char = padding.as_bytes()[pad_index % padding.len()];
        dest[dest_len] = pad_char;
        dest_len += 1;
        pad_index += 1;
    }

    // Write the original string to the destination buffer
    for &byte in str.as_bytes() {
        if dest_len >= dest.len() - 1 {
            break;
        }
        dest[dest_len] = byte;
        dest_len += 1;
    }

    // Null-terminate the destination string
    if dest_len < dest.len() {
        dest[dest_len] = b'\0';
    }

    // Return the length of the output string without the null terminator
    dest_len
}
```

This Rust function `leftpad` replicates the behavior of the C function `leftpad`. It calculates the necessary padding, writes it to the destination buffer, appends the original string, and ensures the result is null-terminated. The function returns the length of the output string excluding the null terminator, just like the C version.