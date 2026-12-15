use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    // Placeholder implementation
    let a = u32::from_le_bytes([first, 0, 0, 0]);
    let b = u32::from_le_bytes([second, 0, 0, 0]);
    let result = (a * b).wrapping_add((a * b) >> 8).wrapping_add((a * b) >> 16).wrapping_add((a * b) >> 24);
    result as u8
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = g_mult(state[i][j], 0x63);
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = g_mult(state[i][j], 0x52);
        }
    }
}
