// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut dest_len = 0;
    let mut npad = 0;

    if str_len < min_len {
        npad = min_len - str_len;
    }

    let padding = if padding.is_empty() { " " } else { padding };
    let padding_bytes = padding.as_bytes();

    // Write padding to destination
    let mut i = 0;
    while dest_len < npad && dest_len < dest.len() - 1 {
        dest[dest_len] = padding_bytes[i % padding_bytes.len()];
        dest_len += 1;
        i += 1;
    }

    // Write original string to destination
    for byte in str.bytes() {
        if dest_len < dest.len() - 1 {
            dest[dest_len] = byte;
            dest_len += 1;
        } else {
            break;
        }
    }

    // Null-terminate the string
    if dest_len < dest.len() {
        dest[dest_len] = b'\0';
    }

    dest_len
}
