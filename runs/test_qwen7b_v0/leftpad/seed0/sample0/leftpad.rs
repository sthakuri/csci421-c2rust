// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut dest_len = 0;
    let mut npad = 0;

    if str_len < min_len {
        npad = min_len - str_len;
    }

    if let Some(dest_end) = dest.get_mut(npad..) {
        let padding_bytes = padding.as_bytes();
        let mut padding_index = 0;

        while dest_len < npad {
            dest_dest_len = padding_bytes[padding_index];
            padding_index = (padding_index + 1) % padding_bytes.len();
        }

        let str_bytes = str.as_bytes();
        for byte in str_bytes.iter().take(dest_dest_len) {
            if let Some(dest_end) = dest.get_mut(dest_len..=dest_len) {
                dest_end[0] = *byte;
                dest_len += 1;
            }
        }

        if let Some(dest_end) = dest.get_mut(dest_len..=dest_len) {
            dest_end[0] = b'\0';
            dest_len += 1;
        }

        dest_len
    } else {
        str_len + npad
    }
}
