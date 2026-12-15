use crate::aes::{NB, NR};
use array_init::array_init;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = array_init::array_init(|_| [0u8; NB]);
    for c in 0..NB {
        for r in 0..4 {
            temp_state[c][r] = g_mult(0x02, state[r][c]) ^ g_mult(0x03, state[(r + 1) % 4][c]) ^ state[(r + 2) % 4][c] ^ state[(r + 3) % 4][c];
        }
    }
    for c in 0..NB {
        for r in 0..4 {
            state[r][c] = temp_state[c][r];
        }
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = array_init::array_init(|_| [0u8; NB]);
    for c in 0..NB {
        for r in 0..4 {
            temp_state[c][r] = g_mult(0x0e, state[r][c]) ^ g_mult(0x0b, state[(r + 1) % 4][c]) ^ g_mult(0x0d, state[(r + 2) % 4][c]) ^ g_mult(0x09, state[(r + 3) % 4][c]);
        }
    }
    for c in 0..NB {
        for r in 0..4 {
            state[r][c] = temp_state[c][r];
        }
    }
}
