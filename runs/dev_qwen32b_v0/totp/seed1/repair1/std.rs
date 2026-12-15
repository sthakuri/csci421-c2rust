// Constants
pub const SIZE_MAX: usize = !0;

// Function Declarations
pub fn memset(s: &mut [u8], c: i32, n: usize) -> &mut [u8] {
    let c = c as u8;
    for i in 0..n.min(s.len()) {
        s[i] = c;
    }
    s
}

pub fn memcpy<'a>(dst: &'a mut [u8], src: &'a [u8], n: usize) -> &'a mut [u8] {
    let len = n.min(dst.len()).min(src.len());
    for i in 0..len {
        dst[i] = src[i];
    }
    dst
}

pub fn strlen(s: &str) -> usize {
    s.chars().count()
}
