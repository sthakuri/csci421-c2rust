// Constants
pub const SIZE_MAX: usize = !0;

// Function Declarations
pub fn memset(s: &mut [u8], c: i32, n: usize) -> &mut [u8] {
    let c_u8 = c as u8;
    for i in 0..n {
        s[i] = c_u8;
    }
    s
}

pub fn memcpy<'a>(dst: &'a mut [u8], src: &'a [u8], n: usize) -> &'a mut [u8] {
    assert!(n <= dst.len() && n <= src.len());
    dst[..n].copy_from_slice(&src[..n]);
    dst
}

pub fn strlen(s: &str) -> usize {
    s.chars().count()
}
