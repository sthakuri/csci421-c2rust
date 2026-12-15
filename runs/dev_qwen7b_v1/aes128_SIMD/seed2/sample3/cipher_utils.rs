use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first as u16;
    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }

        hi_bit_set = first & 0x8000;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1B00;
        }

        second >>= 1;
    }

    p as u8
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = unsafe { _mm_loadu_si128(state_ptr(i)) };
        let sbox_row = sbox(row);
        unsafe { _mm_storeu_si128(state_ptr(i), sbox_row) };
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = unsafe { _mm_loadu_si128(state_ptr(i)) };
        let rsbox_row = rsbox(row);
        unsafe { _mm_storeu_si128(state_ptr(i), rsbox_row) };
    }
}

fn state_ptr(row: usize) -> *mut __m128i {
    unsafe { (state_ptr_offset(row) as *mut __m128i) }
}

fn state_ptr_offset(row: usize) -> usize {
    row * 16
}

const SBOX: [u8; 256] = [
    // ... (same as in the C code)
];

const RSBOX: [u8; 256] = [
    // ... (same as in the C code)
];

fn sbox(value: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..4 {
        let byte = _mm_extract_epi8(value, i);
        let sboxed_byte = SBOX[byte as usize] as i16;
        result = _mm_insert_epi8(result, sboxed_byte, i);
    }
    result
}

fn rsbox(value: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..4 {
        let byte = _mm_extract_epi8(value, i);
        let rsboxed_byte = RSBOX[byte as usize] as i16;
        result = _mm_insert_epi8(result, rsboxed_byte, i);
    }
    result
}
