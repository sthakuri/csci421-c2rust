pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_bytes = str.as_bytes();
    let padding_bytes = padding.as_bytes();
    let str_len = str_bytes.len();
    let padding_len = padding_bytes.len();
    let mut dest_len = 0;

    if str_len >= min_len {
        return str_len;
    }

    let npad = min_len - str_len;

    if dest.is_empty() {
        return str_len + npad;
    }

    while dest_len < npad && dest_len < dest.len() {
        dest[dest_len] = padding_bytes[dest_len % padding_len];
        dest_len += 1;
    }

    for byte in str_bytes.iter().take(min_len - npad) {
        if dest_len < dest.len() {
            dest[dest_len] = *byte;
            dest_len += 1;
        }
    }

    dest[dest_len] = b'\0';
    dest_len
}
