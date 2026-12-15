use crate::aes::{NB, NR};
use std::slice::from_raw_parts;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut product = 0;
    let mut multiplier = second as u16;
    for _ in 0..8 {
        if (multiplier & 1) != 0 {
            product ^= first as u16;
        }
        if product & 0x80 != 0 {
            product = (product << 1) ^ 0x1B;
        } else {
            product = product << 1;
        }
        multiplier >>= 1;
    }
    product as u8
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = from_raw_parts_mut(state[i].as_mut_ptr(), NB);
        for j in 0..NB {
            row[j] = crate::aes::SBOX[row[j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = from_raw_parts_mut(state[i].as_mut_ptr(), NB);
        for j in 0..NB {
            row[j] = crate::aes::RSBOX[row[j] as usize];
        }
    }
}
