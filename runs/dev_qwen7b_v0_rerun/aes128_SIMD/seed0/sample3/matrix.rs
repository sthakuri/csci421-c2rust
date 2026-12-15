use crate::aes::{NB, NR};
pub fn columns(state: &mut [[u8; NB]; 4]) {
    for c in 0..NB {
        let mut temp = [0u8; NB];
        for r in 0..4 {
            temp[r] = g_mult(0x02, state[0][c]) ^ g_mult(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        }
        state[c].copy_from_slice(&temp);
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    for c in 0..NB {
        let mut temp = [0u8; NB];
        for r in 0..4 {
            temp[r] = g_mult(0x0e, state[0][c]) ^ g_mult(0x0b, state[1][c]) ^ g_mult(0x0d, state[2][c]) ^ g_mult(0x09, state[3][c]);
        }
        state[c].copy_from_slice(&temp);
    }
}
