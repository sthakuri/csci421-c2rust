use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

const SBOX: &[u8; 256] = &[
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... (rest of the sbox values)
];

const RSBOX: &[u8; 256] = &[
    0x52, 0x09, 0x6A, 0xD5, 0x30, 0x36, 0xA5, 0x38, 0xBF, 0x40, 0xA3, 0x9E, 0x81, 0xF3, 0xD7, 0xFB,
    // ... (rest of the rsbox values)
];

const RCON: &[u8; 11] = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let mut vec_first = _mm_set1_epi8(first);
    for _ in 0..8 {
        if second & 1 != 0 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }
        second >>= 1;
        vec_first = _mm_set1_epi8(first);
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = row.as_mut_ptr().cast::<u8>();
        for j in 0..NB {
            unsafe {
                row_bytes.add(j).write_unaligned(SBOX[*row_bytes.add(j)])
            }
        }
        _mm_storeu_si128(&state[i][0] as *const _ as *mut __m128i, row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = row.as_mut_ptr().cast::<u8>();
        for j in 0..NB {
            unsafe {
                row_bytes.add(j).write_unaligned(RSBOX[*row_bytes.add(j)])
            }
        }
        _mm_storeu_si128(&state[i][0] as *const _ as *mut __m128i, row);
    }
}
