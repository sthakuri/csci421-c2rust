use crate::aes::{NB, NR, NK};
use std::arch::x86_64::__m128i;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let rcon: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

    for i in 0..NK {
        w[i * NB * NB..(i + 1) * NB * NB].copy_from_slice(&key[i * NB..(i + 1) * NB]);
    }

    for i in NK..NB * (NR + 1) {
        let temp = w[(i - 1) * NB * NB..i * NB * NB].try_into().unwrap();

        let temp_col0 = temp[0];
        let temp_col1 = temp[NB];
        let temp_col2 = temp[2 * NB];
        let temp_col3 = temp[3 * NB];

        let temp_col0_rotated = temp_col1;
        let temp_col1_rotated = temp_col2;
        let temp_col2_rotated = temp_col3;
        let temp_col3_rotated = temp_col0;

        let temp_col0_expanded = g_mult(temp_col0_rotated, 0x02) ^ g_mult(temp_col0_rotated ^ temp_col0_expanded, 0x03) ^ temp_col0_rotated;
        let temp_col1_expanded = g_mult(temp_col1_rotated, 0x02) ^ g_mult(temp_col1_rotated ^ temp_col1_expanded, 0x03) ^ temp_col1_rotated;
        let temp_col2_expanded = g_mult(temp_col2_rotated, 0x02) ^ g_mult(temp_col2_rotated ^ temp_col2_expanded, 0x03) ^ temp_col2_rotated;
        let temp_col3_expanded = g_mult(temp_col3_rotated, 0x02) ^ g_mult(temp_col3_rotated ^ temp_col3_expanded, 0x03) ^ temp_col3_rotated;

        let temp_col0_new = temp_col0_expanded ^ rcon[i / NK] ^ temp_col0_rotated;
        let temp_col1_new = temp_col1_expanded ^ temp_col1_rotated;
        let temp_col2_new = temp_col2_expanded ^ temp_col2_rotated;
        let temp_col3_new = temp_col3_expanded ^ temp_col3_rotated;

        w[i * NB * NB..(i + 1) * NB * NB].copy_from_slice(&[
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
        ]);
    }
}
