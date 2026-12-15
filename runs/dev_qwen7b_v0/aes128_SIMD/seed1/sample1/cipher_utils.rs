use crate::aes::{NB, NR};
use std::mem::transmute;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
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
        state[i] = state[i]
            .iter()
            .map(|&x| unsafe { *std::mem::transmute::<&u8, &u8>(&crate::base64_table[x as usize]) })
            .collect::<Vec<_>>()[..NB]
            .try_into()
            .unwrap();
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        state[i] = state[i]
            .iter()
            .map(|&x| unsafe { *std::mem::transmute::<&u8, &u8>(&crate::base64_table.iter().position(|&&y| y == x).unwrap() as u8) })
            .collect::<Vec<_>>()[..NB]
            .try_into()
            .unwrap();
    }
}
