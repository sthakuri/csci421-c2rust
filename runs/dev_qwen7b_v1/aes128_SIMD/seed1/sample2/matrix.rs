use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

/// Applies column operations to the state matrix.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];

    for c in 0..NB {
        let a = g_mult(state[0][c], 0x02);
        let b = g_mult(state[1][c], 0x03);
        let c_val = state[2][c];
        let d = g_mult(state[3][c], 0x03);

        temp_state[0][c] = a ^ b ^ c_val ^ d;
        temp_state[1][c] = state[0][c] ^ a ^ b ^ c_val;
        temp_state[2][c] = state[0][c] ^ state[1][c] ^ a ^ b;
        temp_state[3][c] = g_mult(state[0][c], 0x03) ^ state[1][c] ^ state[2][c] ^ a;
    }

    state.copy_from_slice(&temp_state);
}

/// Applies inverse column operations to the state matrix.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];

    for c in 0..NB {
        let a = g_mult(state[0][c], 0x0E);
        let b = g_mult(state[1][c], 0x0B);
        let c_val = g_mult(state[2][c], 0x0D);
        let d = g_mult(state[3][c], 0x09);

        temp_state[0][c] = a ^ b ^ c_val ^ d;
        temp_state[1][c] = g_mult(state[0][c], 0x09) ^ b ^ c_val ^ d;
        temp_state[2][c] = g_mult(state[0][c], 0x0D) ^ g_mult(state[1][c], 0x09) ^ c_val ^ d;
        temp_state[3][c] = g_mult(state[0][c], 0x0B) ^ g_mult(state[1][c], 0x0D) ^ g_mult(state[2][c], 0x09) ^ d;
    }

    state.copy_from_slice(&temp_state);
}
