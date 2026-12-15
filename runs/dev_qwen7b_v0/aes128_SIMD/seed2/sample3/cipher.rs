use crate::aes::{NB, NR};
use std::mem::transmute_copy;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state: [[u8; NB]; 4] = unsafe { transmute_copy(in_data, &[]) };
    add(&mut state, &w[..NB * NB]);
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * NB * NB..]);
    unsafe { transmute_copy(&state, out) };
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state: [[u8; NB]; 4] = unsafe { transmute_copy(in_data, &[]) };
    add(&mut state, &w[NR * NB * NB..]);
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[..NB * NB]);
    unsafe { transmute_copy(&state, out) };
}
