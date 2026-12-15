use crate::aes::{NB, NR};
pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }
        hi_bit_set = first & 0x80;
        first = (first << 1) % 0x101;
        if hi_bit_set == 0x80 {
            first ^= 0x1B;
        }
        second >>= 1;
    }
    p
}
pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = [0u8; 16];
        _mm_storeu_si128(row_bytes.as_mut_ptr() as *mut __m128i, row);
        for j in 0..NB {
            row_bytes[j] = g_mult_sse_byte(row_bytes[j], 0x63);
        }
        _mm_storeu_si128(&state[i][0] as *mut _ as *mut __m128i, _mm_loadu_si128(row_bytes.as_ptr() as *const __m128i));
    }
}
pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = [0u8; 16];
        _mm_storeu_si128(row_bytes.as_mut_ptr() as *mut __m128i, row);
        for j in 0..NB {
            row_bytes[j] = g_mult_sse_byte(row_bytes[j], 0x0E);
        }
        _mm_storeu_si128(&state[i][0] as *mut _ as *mut __m128i, _mm_loadu_si128(row_bytes.as_ptr() as *const __m128i));
    }
}
