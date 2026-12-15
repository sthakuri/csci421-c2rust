use crate::aes::{NB, NR};
use std::convert::TryInto;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut a = first as u32;
    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= a;
        }
        if a & 0x80 != 0 {
            a = (a << 1) ^ 0x1B;
        } else {
            a <<= 1;
        }
        second >>= 1;
    }
    result as u8
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = crate::base64::BASE64_TABLE[*byte as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = crate::base64::BASE64_TABLE.iter().position(|&v| v == *byte).unwrap() as u8;
        }
    }
}
