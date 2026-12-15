use crate::aes::{NB};
use crate::aes::{SBOX, RSBOX};

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first;
    let mut second = second;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set == 0x80 {
            first ^= 0x1b;
        }

        second >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = SBOX[state[i][j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = RSBOX[state[i][j] as usize];
        }
    }
}

// Placeholder implementation for add as it's defined in keys.rs
// pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
//     for i in 0..4 {
//         for j in 0..NB {
//             state[i][j] ^= round_key[i][j];
//         }
//     }
// }
