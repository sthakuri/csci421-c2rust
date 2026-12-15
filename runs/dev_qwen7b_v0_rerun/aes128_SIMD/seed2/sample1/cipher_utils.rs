use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first;
    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first = (first << 1) & 0xFF;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }

        second >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = sbox[state[i][j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = rsbox[state[i][j] as usize];
        }
    }
}

const SBOX: [u8; 256] = [
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... rest of the sbox values
];

const RSBOX: [u8; 256] = [
    0x52, 0x09, 0x6A, 0xD5, 0x30, 0x36, 0xA5, 0x38, 0xBF, 0x40, 0xA3, 0x9E, 0x81, 0xF3, 0xD7, 0xFB,
    // ... rest of the rsbox values
];

fn sbox(byte: usize) -> u8 {
    SBOX[byte]
}

fn rsbox(byte: usize) -> u8 {
    RSBOX[byte]
}
