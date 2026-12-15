use crate::aes::{NB, NR};
use crate::cipher_utils::{sub, shift, columns, add};
use crate::matrix::{inv_columns, inv_shift, inv_sub};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..(4 * NB) {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &[[w[i]; NB]; 4]);
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &[[w[round * 4 * NB + i]; NB]; 4]);
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &[[w[NR * 4 * NB + i]; NB]; 4]);
    for i in 0..(4 * NB) {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..(4 * NB) {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &[[w[NR * 4 * NB + i]; NB]; 4]);
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &[[w[round * 4 * NB + i]; NB]; 4]);
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &[[w[i]; NB]; 4]);
    for i in 0..(4 * NB) {
        out[i] = state[i % 4][i / 4];
    }
}
