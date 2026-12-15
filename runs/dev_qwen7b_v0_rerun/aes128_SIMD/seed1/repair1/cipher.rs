use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]]
    ];

    crate::keys::add(&mut state, &w[0..NB * NB]);

    for round in 1..NR {
        crate::matrix::shift(&mut state);
        crate::cipher_utils::sub(&mut state);
        crate::matrix::columns(&mut state);
        crate::keys::add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
    }

    crate::matrix::shift(&mut state);
    crate::cipher_utils::sub(&mut state);
    crate::keys::add(&mut state, &w[NR * NB * NB..(NR + 1) * NB * NB]);

    for i in 0..4 * NB {
        out[i] = state[i / NB][i % NB];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]]
    ];

    crate::keys::add(&mut state, &w[NR * NB * NB..(NR + 1) * NB * NB]);

    for round in (1..NR).rev() {
        crate::matrix::inv_columns(&mut state);
        crate::cipher_utils::inv_sub(&mut state);
        crate::aes::inv_shift(&mut state);
        crate::keys::add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
    }

    crate::matrix::inv_columns(&mut state);
    crate::cipher_utils::inv_sub(&mut state);
    crate::aes::inv_shift(&mut state);
    crate::keys::add(&mut state, &w[0..NB * NB]);

    for i in 0..4 * NB {
        out[i] = state[i / NB][i % NB];
    }
}
