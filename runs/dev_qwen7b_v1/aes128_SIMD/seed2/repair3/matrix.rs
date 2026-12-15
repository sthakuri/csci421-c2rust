use crate::aes::{NB, NR};
use crate::cipher_utils::g_mult;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [state[0][c], state[1][c], state[2][c], state[3][c]];
        let col_02 = g_mult(g_mult(0x02, col[0]), g_mult(0x03, col[1])) ^ col[2] ^ col[3];
        let col_03 = g_mult(g_mult(0x03, col[0]), g_mult(0x02, col[1])) ^ col[2] ^ col[3];
        temp_state[0][c] = col_02;
        temp_state[1][c] = g_mult(g_mult(0x02, col[0]), col[1]);
        temp_state[2][c] = g_mult(g_mult(0x03, col[0]), col[1]);
        temp_state[3][c] = col_03;
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [state[0][c], state[1][c], state[2][c], state[3][c]];
        let col_0e = g_mult(g_mult(g_mult(0x0e, col[0]), g_mult(0x0b, col[1])), g_mult(g_mult(0x0d, col[2]), g_mult(g_mult(0x09, col[3]), 0x01)));
        let col_0b = g_mult(g_mult(g_mult(0x09, col[0]), g_mult(0x0e, col[1])), g_mult(g_mult(0x0b, col[2]), g_mult(g_mult(0x0d, col[3]), 0x01)));
        let col_0d = g_mult(g_mult(g_mult(0x0d, col[0]), g_mult(0x09, col[1])), g_mult(g_mult(0x0e, col[2]), g_mult(g_mult(0x0b, col[3]), 0x01)));
        let col_09 = g_mult(g_mult(g_mult(0x0b, col[0]), g_mult(0x0d, col[1])), g_mult(g_mult(0x09, col[2]), g_mult(g_mult(0x0e, col[3]), 0x01)));
        temp_state[0][c] = col_0e;
        temp_state[1][c] = g_mult(g_mult(g_mult(0x0e, col[0]), col[1]), col[2]);
        temp_state[2][c] = g_mult(g_mult(g_mult(0x0b, col[0]), col[1]), col[2]);
        temp_state[3][c] = col_0b;
    }
    state.copy_from_slice(&temp_state);
}
