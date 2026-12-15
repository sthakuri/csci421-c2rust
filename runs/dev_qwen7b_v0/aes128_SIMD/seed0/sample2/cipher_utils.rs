use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = 0;

    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);

    for _ in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set != 0 {
            first ^= 0x1b;
        }

        second >>= 1;
        let vec_first = _mm_set1_epi8(first);
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    let sbox_bytes = crate::aes::SBOX.as_ref().unwrap().as_bytes();

    for i in 0..4 {
        let row = _mm_loadu_si128(state.as_ptr().offset(i as isize) as *const __m128i);
        let mut row_bytes = [0u8; 16];
        _mm_storeu_si128(row_bytes.as_mut_ptr().cast(), row);

        for j in 0..NB {
            row_bytes[j] = sbox_bytes[row_bytes[j] as usize];
        }

        let new_row = _mm_loadu_si128(row_bytes.as_ptr().cast());
        _mm_storeu_si128(state.as_mut_ptr().offset(i as isize) as *mut __m128i, new_row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    let rsbox_bytes = crate::aes::RSBOX.as_ref().unwrap().as_bytes();

    for i in 0..4 {
        let row = _mm_loadu_si128(state.as_ptr().offset(i as isize) as *const __m128i);
        let mut row_bytes = [0u8; 16];
        _mm_storeu_si128(row_bytes.as_mut_ptr().cast(), row);

        for j in 0..NB {
            row_bytes[j] = rsbox_bytes[row_bytes[j] as usize];
        }

        let new_row = _mm_loadu_si128(row_bytes.as_ptr().cast());
        _mm_storeu_si128(state.as_mut_ptr().offset(i as isize) as *mut __m128i, new_row);
    }
}
