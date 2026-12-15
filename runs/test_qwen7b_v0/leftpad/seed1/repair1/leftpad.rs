// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.chars().count();
    let dest_len = dest.len();
    
    // Determine the number of padding characters needed
    let npad = if str_len >= min_len { 0 } else { min_len - str_len };
    
    // If no destination buffer is provided or it's too small, return the required length
    if dest.is_empty() || dest_len <= npad {
        return str_len + npad;
    }
    
    // Fill the destination buffer with padding
    let padding_bytes = padding.as_bytes();
    for j in 0..npad {
        if j < dest_len - 1 {
            dest[j] = padding_bytes[j % padding_bytes.len()];
        }
    }
    dest[npad] = b'\0'; // Null terminate the string
    
    // Copy the input string to the destination buffer
    let start_index = npad;
    let end_index = start_index + str_len.min(dest_len - start_index - 1);
    for (i, c) in str.char_indices().take(end_index - start_index) {
        dest[start_index + i] = c.to_string().as_bytes()[0];
    }
    
    // Return the total length of the resulting string
    npad + str_len
}
