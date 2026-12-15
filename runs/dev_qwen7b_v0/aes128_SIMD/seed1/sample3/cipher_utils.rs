use crate::aes::{NB, NR};

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = false;
    let mut vec_p = [0u8; 16];
    vec_p[0] = 0;
    let mut vec_first = [first; 16];
    for i in 0..8 {
        if second & 1 == 1 {
            vec_p[0] ^= vec_first[0];
            p = vec_p[0];
        }

        hi_bit_set = first & 0x80 == 0x80;
        first <<= 1;

        if hi_bit_set {
            first ^= 0x1b;
        }

        second >>= 1;
        vec_first.fill(first);
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = state[i];
        for j in 0..NB {
            row[j] = crate::base64::BASE64_TABLE.as_bytes()[row[j] as usize] as u8;
        }
        state[i] = row;
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = state[i];
        for j in 0..NB {
            row[j] = crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == row[j]).unwrap() as u8;
        }
        state[i] = row;
    }
}
