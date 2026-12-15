use std::convert::TryFrom;

// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let mut dest_iter = dest.iter_mut();
    let str_bytes = str.as_bytes();
    let padding_bytes = padding.as_bytes();

    // Calculate the number of padding bytes needed
    let str_len = str_bytes.len();
    let padding_needed = if str_len >= min_len { 0 } else { min_len - str_len };

    // Fill the destination buffer with padding
    for _ in 0..padding_needed {
        if let Some(dest_byte) = dest_iter.next() {
            *dest_byte = padding_bytes[0];
        } else {
            return padding_needed;
        }
    }

    // Copy the input string into the destination buffer
    for byte in str_bytes.iter().cloned() {
        if let Some(dest_byte) = dest_iter.next() {
            *dest_byte = byte;
        } else {
            return str_len;
        }
    }

    // Null-terminate the string
    if let Some(dest_byte) = dest_iter.next() {
        *dest_byte = b'\0';
    }

    // Return the total length of the output string
    str_len + padding_needed
}
