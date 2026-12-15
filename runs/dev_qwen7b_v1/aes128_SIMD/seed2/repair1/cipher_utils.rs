use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    for i in 0..8 {
        if second & 1 == 1 {
            p ^= first << i;
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }
        second >>= 1;
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state.as_ptr().offset(i as isize) as *const __m128i);
        for j in 0..NB {
            let sbox_value = g_mult_sse_byte(row.extract::<u8>(j), 0x01);
            row.insert(j as usize, sbox_value);
        }
        _mm_storeu_si128(state.as_mut_ptr().offset(i as isize) as *mut __m128i, row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state.as_ptr().offset(i as isize) as *const __m128i);
        for j in 0..NB {
            let rsbox_value = g_mult_sse_byte(row.extract::<u8>(j), 0x01);
            row.insert(j as usize, rsbox_value);
        }
        _mm_storeu_si128(state.as_mut_ptr().offset(i as isize) as *mut __m128i, row);
    }
}
