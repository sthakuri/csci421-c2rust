use crate::aes::{NB, NR};
use crate::aes::{g_mult};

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

        if hi_bit_set != 0 {
            first ^= 0x1b;
        }

        second >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    use crate::aes::sbox;
    for i in 0..NB {
        for j in 0..NB {
            state[i][j] = sbox[state[i][j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    use crate::aes::rsbox;
    for i in 0..NB {
        for j in 0..NB {
            state[i][j] = rsbox[state[i][j] as usize];
        }
    }
}
