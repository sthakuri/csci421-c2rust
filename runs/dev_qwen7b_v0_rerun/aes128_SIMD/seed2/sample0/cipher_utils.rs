use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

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
        let mut row = _mm_loadu_si128(state[i].as_ptr() as *const __m128i);
        let sbox_row = load_sbox_row(i);
        row = _mm_xor_si128(row, sbox_row);
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state[i].as_ptr() as *const __m128i);
        let rsbox_row = load_rsbox_row(i);
        row = _mm_xor_si128(row, rsbox_row);
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row);
    }
}

fn load_sbox_row(row_index: usize) -> __m128i {
    let sbox = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
        // ... rest of the sbox data ...
    ];
    let mut row = [0u8; 16];
    for j in 0..4 {
        row[j * 4..(j + 1) * 4].copy_from_slice(&sbox[j * 4..(j + 1) * 4]);
    }
    _mm_loadu_si128(row.as_ptr() as *const __m128i)
}

fn load_rsbox_row(row_index: usize) -> __m128i {
    let rsbox = [
        0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
        // ... rest of the rsbox data ...
    ];
    let mut row = [0u8; 16];
    for j in 0..4 {
        row[j * 4..(j + 1) * 4].copy_from_slice(&rsbox[j * 4..(j + 1) * 4]);
    }
    _mm_loadu_si128(row.as_ptr() as *const __m128i)
}
