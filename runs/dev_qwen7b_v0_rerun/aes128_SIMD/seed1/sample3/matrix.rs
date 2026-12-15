use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        let col = [
            g_mult(0x02, state[0][c]),
            g_mult(0x02, state[1][c]),
            g_mult(0x02, state[2][c]),
            g_mult(0x02, state[3][c]),
        ];
        temp_state[0][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[1][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[2][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[3][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        let col = [
            g_mult(0x0e, state[0][c]),
            g_mult(0x0e, state[1][c]),
            g_mult(0x0e, state[2][c]),
            g_mult(0x0e, state[3][c]),
        ];
        temp_state[0][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[1][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[2][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[3][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
    }
    state.copy_from_slice(&temp_state);
}
