use crate::aes::{NB, NR};
use crate::cipher_utils::{sub, inv_sub};
use crate::matrix::{columns, inv_columns};
use crate::keys::add;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &[[w[i]; NB]; 4]);
    for round in 1..NR {
        sub(&mut state);
        super::aes::shift(&mut state);
        columns(&mut state);
        add(&mut state, &[[w[round * 4 * NB + i]; NB]; 4]);
    }
    sub(&mut state);
    super::aes::shift(&mut state);
    add(&mut state, &[[w[NR * 4 * NB + i]; NB]; 4]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &[[w[NR * 4 * NB + i]; NB]; 4]);
    for round in (1..NR).rev() {
        super::aes::inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &[[w[round * 4 * NB + i]; NB]; 4]);
        inv_columns(&mut state);
    }
    super::aes::inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &[[w[i]; NB]; 4]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
