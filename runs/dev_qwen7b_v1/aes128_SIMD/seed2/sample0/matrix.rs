use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c],
        ];
        let g_mult_02 = 0x02;
        let g_mult_03 = 0x03;
        let col_02 = g_mult(g_mult_02, col[0]) ^ g_mult(g_mult_03, col[1]) ^ col[2] ^ col[3];
        let col_03 = g_mult(g_mult_03, col[0]) ^ g_mult(g_mult_02, col[1]) ^ col[2] ^ col[3];
        let col_03_col_02 = col_03 ^ col_02;
        let col_03_col_02_col = col_03_col_02 ^ col[2];
        temp_state[0][c] = col_03_col_02_col;
        temp_state[1][c] = g_mult(g_mult_02, col[0]);
        temp_state[2][c] = g_mult(g_mult_03, col[0]);
        temp_state[3][c] = col_03_col_02_col;
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c],
        ];
        let g_mult_0e = 0x0E;
        let g_mult_0b = 0x0B;
        let g_mult_0d = 0x0D;
        let g_mult_09 = 0x09;
        let col_0e = g_mult(g_mult_0e, col[0]) ^ g_mult(g_mult_0b, col[1]) ^ g_mult(g_mult_0d, col[2]) ^ g_mult(g_mult_09, col[3]);
        let col_0b = g_mult(g_mult_09, col[0]) ^ g_mult(g_mult_0e, col[1]) ^ g_mult(g_mult_0b, col[2]) ^ g_mult(g_mult_0d, col[3]);
        let col_0d = g_mult(g_mult_0d, col[0]) ^ g_mult(g_mult_09, col[1]) ^ g_mult(g_mult_0e, col[2]) ^ g_mult(g_mult_0b, col[3]);
        let col_09 = g_mult(g_mult_0b, col[0]) ^ g_mult(g_mult_0d, col[1]) ^ g_mult(g_mult_09, col[2]) ^ g_mult(g_mult_0e, col[3]);
        temp_state[0][c] = col_0e;
        temp_state[1][c] = col_0b;
        temp_state[2][c] = col_0d;
        temp_state[3][c] = col_09;
    }
    state.copy_from_slice(&temp_state);
}
