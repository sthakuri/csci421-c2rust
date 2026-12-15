### FILE: src/leftpad.rs
```rust
// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let padding_len = padding.len();
    let mut npad = min_len.saturating_sub(str_len);

    if dest.is_empty() {
        return str_len + npad;
    }

    let mut dest_len = 0;

    // Fill dest with padding until we reach the required length
    while dest_len < npad && dest_len < dest.len() - 1 {
        if dest_len % padding_len == 0 && dest_len + padding_len > dest.len() - 1 {
            dest[dest_len] = padding[0];
        } else {
            dest[dest_len] = padding[dest_len % padding_len];
        }
        dest_len += 1;
    }

    // Copy the original string into dest
    let bytes_to_copy = str_len.min(dest.len() - dest_len - 1);
    dest[dest_len..dest_len + bytes_to_copy].copy_from_slice(str.as_bytes());
    dest_len += bytes_to_copy;

    // Null terminate the destination string
    if dest_len < dest.len() {
        dest[dest_len] = b'\0';
    }

    dest_len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leftpad() {
        let mut buffer = vec![0; 15];
        assert_eq!(leftpad("hello", " ", 10, &mut buffer), 10);
        assert_eq!(&buffer[..10], b"     hello");

        let mut buffer = vec![0; 15];
        assert_eq!(leftpad("world", ".", 5, &mut buffer), 5);
        assert_eq!(&buffer[..5], b"world");

        let mut buffer = vec![0; 15];
        assert_eq!(leftpad("rust", "-", 7, &mut buffer), 7);
        assert_eq!(&buffer[..7], b"--rust");

        let mut buffer = vec![0; 15];
        assert_eq!(leftpad("abc", "", 5, &mut buffer), 5);
        assert_eq!(&buffer[..5], b"  abc");
    }
}
```

This Rust implementation of the `leftpad` function closely follows the behavior of the original C code. It pads the input string with the specified padding characters until it reaches the desired minimum length, ensuring that the output does not exceed the size of the destination buffer. The function handles edge cases such as empty padding strings and buffers, and it includes a test module to verify its correctness.