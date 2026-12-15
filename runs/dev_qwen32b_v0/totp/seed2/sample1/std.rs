// Constants
pub const SIZE_MAX: usize = !0;
// Function Declarations
pub fn memset(s: &mut [u8], c: i32, n: usize) -> &mut [u8] {
    let byte = c as u8;
    let len = s.len();
    for i in 0..n.min(len) {
        s[i] = byte;
    }
    s
}

pub fn memcpy<'a>(dst: &'a mut [u8], src: &'a [u8], n: usize) -> &'a mut [u8] {
    let src_len = src.len();
    let dst_len = dst.len();
    for i in 0..n.min(src_len).min(dst_len) {
        dst[i] = src[i];
    }
    dst
}

pub fn strlen(s: &str) -> usize {
    s.len()
}
