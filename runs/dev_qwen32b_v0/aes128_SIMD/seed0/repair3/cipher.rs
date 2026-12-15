use crate::aes::{NB, NR};
use crate::cipher_utils::{inv_sub, sub};
use crate::keys::add;
use crate::matrix::{columns, inv_columns};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    let mut round_key = [[0u8; NB]; 4];
    round_key.copy_from_slice(&w[..4 * NB]);
    add(&mut state, &round_key);
    for round in 1..NR {
        sub(&mut state);
        crate::aes::shift(&mut state);
        columns(&mut state);
        round_key.copy_from_slice(&w[round * 4 * NB..(round + 1) * 4 * NB]);
        add(&mut state, &round_key);
    }
    sub(&mut state);
    crate::aes::shift(&mut state);
    round_key.copy_from_slice(&w[NR * 4 * NB..]);
    add(&mut state, &round_key);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    let mut round_key = [[0u8; NB]; 4];
    round_key.copy_from_slice(&w[NR * 4 * NB..]);
    add(&mut state, &round_key);
    for round in (1..NR).rev() {
        crate::aes::inv_shift(&mut state);
        inv_sub(&mut state);
        round_key.copy_from_slice(&w[round * 4 * NB..(round + 1) * 4 * NB]);
        add(&mut state, &round_key);
        inv_columns(&mut state);
    }
    crate::aes::inv_shift(&mut state);
    inv_sub(&mut state);
    round_key.copy_from_slice(&w[..4 * NB]);
    add(&mut state, &round_key);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
