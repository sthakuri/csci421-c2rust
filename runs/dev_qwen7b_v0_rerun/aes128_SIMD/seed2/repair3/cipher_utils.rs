use crate::aes::{NB, NR};

pub fn g_mult(first: u8, second: u8) -> u8 {
    // Define the multiplication logic here
    // This is a placeholder for the actual implementation
    first * second
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= 0x01;
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= 0x01;
        }
    }
}
