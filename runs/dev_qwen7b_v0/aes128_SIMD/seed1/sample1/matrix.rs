use crate::aes::{NB, NR};
use std::mem::transmute;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        let a = g_mult(state[0][c], 2) ^ g_mult(state[1][c], 3) ^ state[2][c] ^ state[3][c];
        let b = state[0][c] ^ g_mult(state[1][c], 2) ^ g_mult(state[2][c], 3) ^ state[3][c];
        let c = state[0][c] ^ state[1][c] ^ g_mult(state[2][c], 2) ^ g_mult(state[3][c], 3);
        let d = g_mult(state[0][c], 3) ^ state[1][c] ^ state[2][c] ^ g_mult(state[3][c], 2);

        temp_state[0][c] = a;
        temp_state[1][c] = b;
        temp_state[2][c] = c;
        temp_state[3][c] = d;
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        let a = g_mult(state[0][c], 14) ^ g_mult(state[1][c], 11) ^ g_mult(state[2][c], 13) ^ g_mult(state[3][c], 9);
        let b = g_mult(state[0][c], 9) ^ g_mult(state[1][c], 14) ^ g_mult(state[2][c], 11) ^ g_mult(state[3][c], 13);
        let c = g_mult(state[0][c], 13) ^ g_mult(state[1][c], 9) ^ g_mult(state[2][c], 14) ^ g_mult(state[3][c], 11);
        let d = g_mult(state[0][c], 11) ^ g_mult(state[1][c], 13) ^ g_mult(state[2][c], 9) ^ g_mult(state[3][c], 14);

        temp_state[0][c] = a;
        temp_state[1][c] = b;
        temp_state[2][c] = c;
        temp_state[3][c] = d;
    }
    state.copy_from_slice(&temp_state);
}
