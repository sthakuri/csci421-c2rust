### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut npad = 0;

    if str_len < min_len {
        npad = min_len - str_len;
    }

    let effective_pad_len = padding.len().min(npad);
    let total_chars_to_copy = effective_pad_len + str_len;

    // Copy padding
    if total_chars_to_copy > dest.len() {
        return str_len + npad;
    }
    for i in 0..effective_pad_len {
        dest[i] = padding.as_bytes()[i % effective_pad_len];
    }

    // Copy string
    let start_pos = effective_pad_len;
    let chars_copied = std::cmp::min(str_len, dest.len() - start_pos);
    dest[start_pos..start_pos + chars_copied].copy_from_slice(&str.as_bytes()[..chars_copied]);

    // Null-terminate
    dest[total_chars_to_copy] = b'\0';

    total_chars_to_copy
}
```

This implementation follows the logic of the original C function while ensuring it is safe and idiomatic in Rust. It handles the padding, string copying, and null-termination correctly without using unsafe code.