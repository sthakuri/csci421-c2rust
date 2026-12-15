use crate::aes::{NB, NR};
use std::mem::transmute;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state: [[u8; NB]; 4] = transmute(*in_data);
    let mut state = state.map(|v| v.to_vec());

    add(&mut state, &w[0..NB * NB]);

    for round in 1..NR {
        inv_sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
    }

    inv_sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * NB * NB..]);

    *out = transmute(state);
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state: [[u8; NB]; 4] = transmute(*in_data);
    let mut state = state.map(|v| v.to_vec());

    add(&mut state, &w[NR * NB * NB..]);

    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
        inv_columns(&mut state);
    }

    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[0..NB * NB]);

    *out = transmute(state);
}
