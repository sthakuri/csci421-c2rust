// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let mut dest_len = 0;
    let mut npad = 0;

    if str_len < min_len {
        npad = min_len - str_len;
    }

    if let Some(dest_end) = dest.get_mut(..npad) {
        let padding_bytes = padding.as_bytes();
        let mut padding_index = 0;

        while dest_len < npad {
            dest_end[dest_len] = padding_bytes[padding_index];
            padding_index = (padding_index + 1) % padding_bytes.len();
            dest_len += 1;
        }
    } else {
        // If the destination buffer is too small, return the required length
        return str_len + npad;
    }

    if let Some(dest_end) = dest.get_mut(npad..) {
        let str_bytes = str.as_bytes();

        for byte in str_bytes.iter().take(dest.len() - npad - 1) {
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
        // If the destination buffer is too small, return the required length
        return str_len + npad;
    }
}
