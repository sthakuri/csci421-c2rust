use crate::aes::{NB, NR};
use crate::aes::{SBOX, RSBOX};

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut first = first;
    let mut second = second;

    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }

        if first & 0x80 != 0 {
            first = (first << 1) ^ 0x1b;
        } else {
            first <<= 1;
        }

        second >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = SBOX[*byte as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = RSBOX[*byte as usize];
        }
    }
}

pub fn shift(state: &mut [[u8; super::aes::NB]; 4]) {
    super::aes::shift(state);
}

pub fn inv_shift(state: &mut [[u8; super::aes::NB]; 4]) {
    super::aes::inv_shift(state);
}

pub fn columns(state: &mut [[u8; super::aes::NB]; 4]) {
    super::matrix::columns(state);
}

pub fn inv_columns(state: &mut [[u8; super::aes::NB]; 4]) {
    super::matrix::inv_columns(state);
}

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..NB {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}
