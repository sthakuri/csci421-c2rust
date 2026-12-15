use crate::aes::{NB, NR};
use crate::aes::{sbox, rsbox};

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first;
    let mut second = second;
    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set != 0 {
            first ^= 0x1b;
        }
        second >>= 1;
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = sbox[*byte as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = rsbox[*byte as usize];
        }
    }
}
