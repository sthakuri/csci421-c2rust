use crate::aes::{NB, NR};
pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut multiplier = second;
    for _ in 0..8 {
        if multiplier & 1 != 0 {
            result ^= first;
        }
        first <<= 1;
        if first & 0x100 != 0 {
            first ^= 0x1b;
        }
        multiplier >>= 1;
    }
    result
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        state[i].iter_mut().for_each(|byte| *byte = crate::base64::BASE64_TABLE.bytes().nth(*byte as usize).unwrap() as u8);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        state[i].iter_mut().for_each(|byte| *byte = crate::base64::BASE64_TABLE.bytes().position(|b| b == *byte as u8).unwrap() as u8);
    }
}
