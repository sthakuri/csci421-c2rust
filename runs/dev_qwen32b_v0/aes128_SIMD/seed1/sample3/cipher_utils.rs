use crate::aes::{NB};
use crate::aes::{sbox, rsbox};

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut f = first;
    let mut s = second;
    for _ in 0..8 {
        if s & 1 == 1 {
            p ^= f;
        }
        hi_bit_set = f & 0x80;
        f <<= 1;
        if hi_bit_set != 0 {
            f ^= 0x1b;
        }
        s >>= 1;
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
