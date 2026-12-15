use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;

    for i in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set {
            first ^= 0x1B;
        }

        second >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    let sbox: [u8; 256] = [
        // ... (copy the sbox array from aes.h here)
    ];

    for i in 0..4 {
        let row = _mm_loadu_si128(state[i].as_ptr() as *const __m128i);
        let mut new_row = row;

        for j in 0..NB {
            let byte = _mm_extract_epi8(row, j);
            new_row = _mm_insert_epi8(new_row, sbox[byte as usize], j);
        }

        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, new_row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    let rsbox: [u8; 256] = [
        // ... (copy the rsbox array from aes.h here)
    ];

    for i in 0..4 {
        let row = _mm_loadu_si128(state[i].as_ptr() as *const __m128i);
        let mut new_row = row;

        for j in 0..NB {
            let byte = _mm_extract_epi8(row, j);
            new_row = _mm_insert_epi8(new_row, rsbox[byte as usize], j);
        }

        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, new_row);
    }
}
