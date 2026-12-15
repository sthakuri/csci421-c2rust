use crate::aes::{NB, NR};
use super::base64::{BASE64_TABLE};

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;

    let mut a = first;
    let mut b = second;

    for _ in 0..8 {
        if b & 1 == 1 {
            p ^= a;
        }

        hi_bit_set = a & 0x80;
        a <<= 1;
        if hi_bit_set {
            a ^= 0x1b;
        }

        b >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = BASE64_TABLE[state[i][j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = BASE64_TABLE.iter().position(|&x| x == state[i][j]).unwrap() as u8;
        }
    }
}
