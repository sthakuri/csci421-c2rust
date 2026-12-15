use crate::aes::{NB, NR};
use crate::cipher_utils::{sub, shift, columns, add};
use crate::matrix::{inv_columns, inv_shift};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..(4 * NB) {
        state[i % 4][i / 4] = in_data[i];
    }

    add(&mut state, &w[0..NB * 4].try_into().unwrap());

    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB].try_into().unwrap());
    }

    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * 4 * NB..].try_into().unwrap());

    for i in 0..(4 * NB) {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..(4 * NB) {
        state[i % 4][i / 4] = in_data[i];
    }

    add(&mut state, &w[NR * 4 * NB..].try_into().unwrap());

    for round in (1..NR).rev() {
        inv_shift(&mut state);
        crate::cipher_utils::inv_sub(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB].try_into().unwrap());
        inv_columns(&mut state);
    }

    inv_shift(&mut state);
    crate::cipher_utils::inv_sub(&mut state);
    add(&mut state, &w[0..NB * 4].try_into().unwrap());

    for i in 0..(4 * NB) {
        out[i] = state[i % 4][i / 4];
    }
}
