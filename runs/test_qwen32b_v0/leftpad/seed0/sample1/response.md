### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut dest_len = 0;
    let mut padding_iter = padding.chars().cycle();

    // Determine the number of padding characters needed
    let mut npad = 0;
    if str_len < min_len {
        npad = min_len - str_len;
    }

    // Write padding characters to the destination buffer
    while dest_len < npad && dest_len < dest.len() - 1 {
        if let Some(c) = padding_iter.next() {
            if c.len_utf8() + dest_len > dest.len() - 1 {
                break;
            }
            let len = c.encode_utf8(&mut dest[dest_len..]).len();
            dest_len += len;
        }
    }

    // Write the original string to the destination buffer
    for c in str.chars() {
        if dest_len < dest.len() - 1 {
            if c.len_utf8() + dest_len > dest.len() - 1 {
                break;
            }
            let len = c.encode_utf8(&mut dest[dest_len..]).len();
            dest_len += len;
        } else {
            break;
        }
    }

    // Null-terminate the string
    if dest_len < dest.len() {
        dest[dest_len] = 0;
    }

    dest_len
}
```

This Rust implementation mirrors the behavior of the original C code. It handles UTF-8 encoded strings correctly and ensures that the destination buffer is null-terminated if there is space available. The function returns the length of the output string, similar to the C version.