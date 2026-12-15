use crate::aes::{NB, NR};
use crate::cipher_utils::{sub, shift, columns, add};
use crate::matrix::{inv_columns, inv_shift};

fn copy_to_2d_array(slice: &[u8], array: &mut [[u8; NB]; NB]) {
    for i in 0..(NB * NB) {
        array[i / NB][i % NB] = slice[i];
    }
}

fn copy_from_2d_array(array: &[[u8; NB]; NB], slice: &mut [u8]) {
    for i in 0..(NB * NB) {
        slice[i] = array[i / NB][i % NB];
    }
}

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; NB];
    copy_to_2d_array(in_data, &mut state);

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

    copy_from_2d_array(&state, out);
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; NB];
    copy_to_2d_array(in_data, &mut state);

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

    copy_from_2d_array(&state, out);
}
