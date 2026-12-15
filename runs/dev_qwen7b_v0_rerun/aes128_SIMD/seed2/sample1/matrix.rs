use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = &state[..][c];
        temp_state[0][c] = g_mult(col[0], 0x02) ^ g_mult(col[1], 0x03) ^ col[2] ^ col[3];
        temp_state[1][c] = col[0] ^ g_mult(col[1], 0x02) ^ g_mult(col[2], 0x03) ^ col[3];
        temp_state[2][c] = col[0] ^ col[1] ^ g_mult(col[2], 0x02) ^ g_mult(col[3], 0x03);
        temp_state[3][c] = g_mult(col[0], 0x03) ^ col[1] ^ col[2] ^ g_mult(col[3], 0x02);
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = &state[..][c];
        temp_state[0][c] = g_mult(col[0], 0x0E) ^ g_mult(col[1], 0x0B) ^ g_mult(col[2], 0x0D) ^ g_mult(col[3], 0x09);
        temp_state[1][c] = g_mult(col[0], 0x09) ^ g_mult(col[1], 0x0E) ^ g_mult(col[2], 0x0B) ^ g_mult(col[3], 0x0D);
        temp_state[2][c] = g_mult(col[0], 0x0D) ^ g_mult(col[1], 0x09) ^ g_mult(col[2], 0x0E) ^ g_mult(col[3], 0x0B);
        temp_state[3][c] = g_mult(col[0], 0x0B) ^ g_mult(col[1], 0x0D) ^ g_mult(col[2], 0x09) ^ g_mult(col[3], 0x0E);
    }
    state.copy_from_slice(&temp_state);
}
