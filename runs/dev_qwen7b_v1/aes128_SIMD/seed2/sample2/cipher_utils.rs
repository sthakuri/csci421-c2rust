use crate::aes::{NB, NR};
use std::mem::transmute_copy;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            result ^= first;
        }
        if first & 0x80 == 0x80 {
            carry = 0x1b;
        } else {
            carry = 0;
        }
        first <<= 1;
        first |= carry;
        second >>= 1;
    }
    result
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    let sbox = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5,
        // ... rest of the sbox values
    ];

    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = sbox[state[i][j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    let rsbox = [
        0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38,
        // ... rest of the rsbox values
    ];

    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = rsbox[state[i][j] as usize];
        }
    }
}
