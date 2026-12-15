use crate::aes::{NB, NR};
use std::arch::x86_64::*;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut product = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            product ^= first.rotate_left(i);
        }
        carry <<= 1;
        if first & 0x80 == 0x80 {
            carry |= 0x01;
        }
        first <<= 1;
    }
    if carry & 0x1B == 0x1B {
        product ^= 0x1B;
    }
    product
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128((state[i]).as_ptr() as *const __m128i);
        let subbed_row = _mm_xor_si128(row, _mm_loadu_si128(crate::aes::SBOX.as_ptr()));
        _mm_storeu_si128((state[i]).as_mut_ptr() as *mut __m128i, subbed_row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128((state[i]).as_ptr() as *const __m128i);
        let subbed_row = _mm_xor_si128(row, _mm_loadu_si128(crate::aes::RSBOX.as_ptr()));
        _mm_storeu_si128((state[i]).as_mut_ptr() as *mut __m128i, subbed_row);
    }
}
