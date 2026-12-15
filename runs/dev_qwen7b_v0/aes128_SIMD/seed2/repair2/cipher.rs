use crate::aes::{NB, NR};
use std::slice::from_raw_parts;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state = from_raw_parts(in_data.as_ptr(), 4 * NB);
    let mut state_matrix = [[0u8; NB]; 4];
    for i in 0..4 {
        for j in 0..NB {
            state_matrix[i][j] = state[i * NB + j];
        }
    }

    add(&mut state_matrix, &w[..4 * NB]);
    for round in 1..NR {
        sub(&mut state_matrix);
        shift(&mut state_matrix);
        columns(&mut state_matrix);
        add(&mut state_matrix, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }
    sub(&mut state_matrix);
    shift(&mut state_matrix);
    add(&mut state_matrix, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state_matrix[i][j];
        }
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state = from_raw_parts(in_data.as_ptr(), 4 * NB);
    let mut state_matrix = [[0u8; NB]; 4];
    for i in 0..4 {
        for j in 0..NB {
            state_matrix[i][j] = state[i * NB + j];
        }
    }

    add(&mut state_matrix, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);
    for round in (1..NR).rev() {
        inv_shift(&mut state_matrix);
        inv_sub(&mut state_matrix);
        add(&mut state_matrix, &w[round * 4 * NB..(round + 1) * 4 * NB]);
        inv_columns(&mut state_matrix);
    }
    inv_shift(&mut state_matrix);
    inv_sub(&mut state_matrix);
    add(&mut state_matrix, &w[0..4 * NB]);

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state_matrix[i][j];
        }
    }
}
