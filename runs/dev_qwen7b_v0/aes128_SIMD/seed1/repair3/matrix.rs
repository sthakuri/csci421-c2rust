use crate::aes::{NB, NR};
use crate::cipher_utils::g_mult;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    for c in 0..NB {
        let temp = [
            g_mult(state[0][c], 0x02) ^ g_mult(state[1][c], 0x03) ^ state[2][c] ^ state[3][c],
            state[0][c] ^ g_mult(state[1][c], 0x02) ^ g_mult(state[2][c], 0x03) ^ state[3][c],
            state[0][c] ^ state[1][c] ^ g_mult(state[2][c], 0x02) ^ g_mult(state[3][c], 0x03),
            g_mult(state[0][c], 0x03) ^ state[1][c] ^ state[2][c] ^ g_mult(state[3][c], 0x02)
        ];
        state[0][c] = temp[0];
        state[1][c] = temp[1];
        state[2][c] = temp[2];
        state[3][c] = temp[3];
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    for c in 0..NB {
        let temp = [
            g_mult(state[0][c], 0x0E) ^ g_mult(state[1][c], 0x0B) ^ g_mult(state[2][c], 0x0D) ^ g_mult(state[3][c], 0x09),
            g_mult(state[0][c], 0x09) ^ g_mult(state[1][c], 0x0E) ^ g_mult(state[2][c], 0x0B) ^ g_mult(state[3][c], 0x0D),
            g_mult(state[0][c], 0x0D) ^ g_mult(state[1][c], 0x09) ^ g_mult(state[2][c], 0x0E) ^ g_mult(state[3][c], 0x0B),
            g_mult(state[0][c], 0x0B) ^ g_mult(state[1][c], 0x0D) ^ g_mult(state[2][c], 0x09) ^ g_mult(state[3][c], 0x0E)
        ];
        state[0][c] = temp[0];
        state[1][c] = temp[1];
        state[2][c] = temp[2];
        state[3][c] = temp[3];
    }
}
