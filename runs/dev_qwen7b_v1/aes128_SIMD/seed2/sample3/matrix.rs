use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        for r in 0..4 {
            temp_state[r][c] = g_mult(state[r][c], match c {
                0 => 0x02,
                1 => 0x03,
                2 => 1,
                3 => 1,
                _ => unreachable!(),
            });
        }
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        for r in 0..4 {
            temp_state[r][c] = g_mult(state[r][c], match c {
                0 => 0x0E,
                1 => 0x0B,
                2 => 0x0D,
                3 => 0x09,
                _ => unreachable!(),
            });
        }
    }
    state.copy_from_slice(&temp_state);
}
