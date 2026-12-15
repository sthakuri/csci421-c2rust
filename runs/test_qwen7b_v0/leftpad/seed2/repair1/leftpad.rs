// Function Declarations
pub fn leftpad(str: &str, padding: &str, min_len: usize, dest: &mut [u8]) -> usize {
    let str_len = str.len();
    let padding_len = padding.len();
    let mut dest_len = 0;
    let mut npad = 0;

    if str_len < min_len {
        npad = min_len - str_len;
    }

    if let Some(dest_end) = dest.get_mut(..npad) {
        for _ in 0..npad {
            if let Some(&p) = padding.as_bytes().get(dest_len % padding_len) {
                dest_end[dest_len] = p;
                dest_len += 1;
            } else {
                unreachable!("Padding should always have at least one character");
            }
        }
    }

    if let Some(dest_end) = dest.get_mut(dest_len..) {
        for byte in str.as_bytes() {
            if let Some(dest_end) = dest_end.get_mut(0..1) {
                dest_end[0] = *byte;
                dest_len += 1;
            } else {
                break; // Stop writing once we reach the destination buffer's limit
            }
        }
    }

    dest_len
}
