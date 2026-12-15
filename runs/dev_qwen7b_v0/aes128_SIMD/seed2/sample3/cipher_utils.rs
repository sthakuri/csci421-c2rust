use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = false;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }
        hi_bit_set = first & 0x80 == 1;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1b;
        }
        second >>= 1;
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = unsafe { __m128i::from_array(state[i]) };
        let sbox_row = unsafe { __m128i::from_array([BASE64_TABLE[idx as usize] for idx in state[i]]) };
        row = __m128i::xor(row, sbox_row);
        state[i] = unsafe { row.to_array() };
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = unsafe { __m128i::from_array(state[i]) };
        let rsbox_row = unsafe { __m128i::from_array([BASE64_TABLE[idx as usize] for idx in state[i]]) };
        row = __m128i::xor(row, rsbox_row);
        state[i] = unsafe { row.to_array() };
    }
}
