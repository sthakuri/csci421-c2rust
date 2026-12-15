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

