use crate::aes::{NB, NR};
use crate::cipher_utils::{add, sub};
use crate::matrix::{columns, inv_columns};
use crate::keys::add as add_round_key;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add_round_key(&mut state, &w[0..NB]);
    for round in 1..NR {
        sub(&mut state);
        super::aes::shift(&mut state);
        columns(&mut state);
        add_round_key(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }
    sub(&mut state);
    super::aes::shift(&mut state);
    add_round_key(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add_round_key(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);
    for round in (1..NR).rev() {
        super::aes::inv_shift(&mut state);
        super::cipher_utils::inv_sub(&mut state);
        add_round_key(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
        inv_columns(&mut state);
    }
    super::aes::inv_shift(&mut state);
    super::cipher_utils::inv_sub(&mut state);
    add_round_key(&mut state, &w[0..NB]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
