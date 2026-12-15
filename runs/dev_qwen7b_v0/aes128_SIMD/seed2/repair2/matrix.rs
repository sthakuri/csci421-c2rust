use crate::aes::{NB, NR};
use std::slice::from_raw_parts_mut;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c],
        ];

        let res = [
            g_mult(col[0], 2),
            g_mult(col[1], 3),
            col[2],
            g_mult(col[3], 3),
        ];

        for i in 0..4 {
            temp_state[i][c] = res[i];
        }
    }

    for i in 0..4 {
        for c in 0..NB {
            state[i][c] = temp_state[i][c];
        }
    }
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

        let res = [
            g_mult(col[0], 0xE),
            g_mult(col[1], 0xB),
            g_mult(col[2], 0xD),
            g_mult(col[3], 0x9),
        ];

        for i in 0..4 {
            temp_state[i][c] = res[i];
        }
    }

    for i in 0..4 {
        for c in 0..NB {
            state[i][c] = temp_state[i][c];
        }
    }
}
