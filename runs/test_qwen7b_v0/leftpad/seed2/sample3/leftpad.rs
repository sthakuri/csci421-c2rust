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
