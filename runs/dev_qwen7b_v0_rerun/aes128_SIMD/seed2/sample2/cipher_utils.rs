use crate::aes::{NB, NR};
pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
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
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = crate::base64::BASE64_TABLE.chars().position(|c| c as u8 == state[i][j]).unwrap() as u8;
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = crate::base64::BASE64_TABLE.chars().position(|c| c as u8 == state[i][j]).unwrap() as u8;
        }
    }
}
