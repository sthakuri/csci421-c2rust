use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut mask = 0x01;

    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= first ^ carry;
        }

        carry = if first & 0x80 != 0 { 0x1b } else { 0 };

        first <<= 1;
        second >>= 1;
    }

    result
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = crate::base64::g_mult_sse_byte(state[i][j], crate::aes::sbox[state[i][j] as usize]);
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = crate::base64::g_mult_sse_byte(state[i][j], crate::aes::rsbox[state[i][j] as usize]);
        }
    }
}
