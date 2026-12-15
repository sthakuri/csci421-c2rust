use crate::aes::{NB, NR};
use crate::cipher_utils::{add, inv_sub, sub};
use crate::matrix::{columns, inv_columns};
use crate::keys::expansion;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &unsafe { std::slice::from_raw_parts(w.as_ptr(), 4 * NB).try_into().unwrap() });
    for round in 1..NR {
        sub(&mut state);
        crate::aes::shift(&mut state);
        columns(&mut state);
        add(&mut state, &unsafe { std::slice::from_raw_parts(w[round * 4 * NB..].as_ptr(), 4 * NB).try_into().unwrap() });
    }
    sub(&mut state);
    crate::aes::shift(&mut state);
    add(&mut state, &unsafe { std::slice::from_raw_parts(w[NR * 4 * NB..].as_ptr(), 4 * NB).try_into().unwrap() });
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &unsafe { std::slice::from_raw_parts(w[NR * 4 * NB..].as_ptr(), 4 * NB).try_into().unwrap() });
    for round in (1..NR).rev() {
        crate::aes::inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &unsafe { std::slice::from_raw_parts(w[round * 4 * NB..].as_ptr(), 4 * NB).try_into().unwrap() });
        inv_columns(&mut state);
    }
    crate::aes::inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &unsafe { std::slice::from_raw_parts(w.as_ptr(), 4 * NB).try_into().unwrap() });
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
