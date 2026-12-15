use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_by_2(g_mult_by_3(state[0][c])) ^ g_mult_by_3(state[1][c]) ^ state[2][c] ^ state[3][c];
        temp_state[1][c] = g_mult_by_3(state[0][c]) ^ g_mult_by_2(state[1][c]) ^ g_mult_by_3(state[2][c]) ^ state[3][c];
        temp_state[2][c] = g_mult_by_3(state[0][c]) ^ g_mult_by_3(state[1][c]) ^ g_mult_by_2(state[2][c]) ^ state[3][c];
        temp_state[3][c] = g_mult_by_2(g_mult_by_3(state[0][c])) ^ g_mult_by_3(state[1][c]) ^ state[2][c] ^ g_mult_by_2(state[3][c]);
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_by_14(g_mult_by_11(g_mult_by_13(state[0][c]))) ^ g_mult_by_13(g_mult_by_11(state[1][c])) ^ g_mult_by_11(state[2][c]) ^ g_mult_by_14(state[3][c]);
        temp_state[1][c] = g_mult_by_11(g_mult_by_13(g_mult_by_14(state[0][c]))) ^ g_mult_by_14(g_mult_by_11(state[1][c])) ^ g_mult_by_13(state[2][c]) ^ g_mult_by_11(state[3][c]);
        temp_state[2][c] = g_mult_by_13(g_mult_by_14(g_mult_by_11(state[0][c]))) ^ g_mult_by_11(g_mult_by_13(state[1][c])) ^ g_mult_by_14(state[2][c]) ^ g_mult_by_13(state[3][c]);
        temp_state[3][c] = g_mult_by_14(g_mult_by_11(g_mult_by_13(state[0][c]))) ^ g_mult_by_13(g_mult_by_14(state[1][c])) ^ g_mult_by_11(state[2][c]) ^ g_mult_by_14(state[3][c]);
    }
    state.copy_from_slice(&temp_state);
}

fn g_mult_by_2(x: u8) -> u8 {
    x << 1 | (x >> 7 & 1)
}

fn g_mult_by_3(x: u8) -> u8 {
    g_mult_by_2(x) ^ x
}

fn g_mult_by_11(x: u8) -> u8 {
    g_mult_by_2(g_mult_by_5(x)) ^ g_mult_by_5(x)
}

fn g_mult_by_13(x: u8) -> u8 {
    g_mult_by_2(g_mult_by_6(x)) ^ g_mult_by_6(x)
}

fn g_mult_by_14(x: u8) -> u8 {
    g_mult_by_2(g_mult_by_7(x)) ^ g_mult_by_7(x)
}
