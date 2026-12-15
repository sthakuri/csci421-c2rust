use crate::aes::{NB, NR};

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }
        hi_bit_set = first & 0x80;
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
        for j in 0..NB {
            state[i][j] = SUB_BOX[state[i][j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = INV_SUB_BOX[state[i][j] as usize];
        }
    }
}

const SUB_BOX: [u8; 256] = [
    // ... (the same as in the original C code)
];
const INV_SUB_BOX: [u8; 256] = [
    // ... (the same as in the original C code)
];
