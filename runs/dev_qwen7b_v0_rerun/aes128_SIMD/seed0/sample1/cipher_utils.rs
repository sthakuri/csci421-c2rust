use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);
    for i in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1b;
        }
        second >>= 1;
        vec_first = _mm_set1_epi8(first);
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const u8 as *const __m128i);
        let sbox_row = _mm_loadu_si128(&BASE64_TABLE[0] as *const u8 as *const __m128i);
        let shuffled_row = _mm_shuffle_epi8(row, sbox_row);
        _mm_storeu_si128(&state[i][0] as *mut u8 as *mut __m128i, shuffled_row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const u8 as *const __m128i);
        let rsbox_row = _mm_loadu_si128(&BASE64_TABLE[0] as *const u8 as *const __m128i);
        let shuffled_row = _mm_shuffle_epi8(row, rsbox_row);
        _mm_storeu_si128(&state[i][0] as *mut u8 as *mut __m128i, shuffled_row);
    }
}
