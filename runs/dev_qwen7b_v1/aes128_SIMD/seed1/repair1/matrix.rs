use crate::aes::{NB, NR};
use crate::cipher_utils::g_mult;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];

    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c]
        ];

        let temp_col = [
            col[0] ^ g_mult(col[1], 0x02) ^ g_mult(col[2], 0x03) ^ col[3],
            col[1] ^ col[0] ^ g_mult(col[2], 0x02) ^ g_mult(col[3], 0x03),
            col[2] ^ col[0] ^ col[1] ^ g_mult(col[3], 0x02) ^ g_mult(col[3], 0x03),
            col[3] ^ g_mult(col[0], 0x03) ^ col[1] ^ col[2] ^ g_mult(col[3], 0x02)
        ];

        temp_state[c] = temp_col[0];
        temp_state[c + NB] = temp_col[1];
        temp_state[c + 2 * NB] = temp_col[2];
        temp_state[c + 3 * NB] = temp_col[3];
    }

    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<[u8; NB]>>());
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];

    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c]
        ];

        let temp_col = [
            col[0] ^ g_mult(col[1], 0x0e) ^ g_mult(col[2], 0x0b) ^ g_mult(col[3], 0x0d) ^ g_mult(col[3], 0x09),
            g_mult(col[0], 0x09) ^ col[1] ^ g_mult(col[2], 0x0e) ^ g_mult(col[3], 0x0b) ^ g_mult(col[3], 0x0d),
            g_mult(col[0], 0x0d) ^ g_mult(col[1], 0x09) ^ col[2] ^ g_mult(col[3], 0x0e) ^ g_mult(col[3], 0x0b),
            g_mult(col[0], 0x0b) ^ g_mult(col[1], 0x0d) ^ g_mult(col[2], 0x09) ^ col[3] ^ g_mult(col[3], 0x0e)
        ];

        temp_state[c] = temp_col[0];
        temp_state[c + NB] = temp_col[1];
        temp_state[c + 2 * NB] = temp_col[2];
        temp_state[c + 3 * NB] = temp_col[3];
    }

    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<[u8; NB]>>());
}
