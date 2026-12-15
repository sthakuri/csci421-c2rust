use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]]
    ];

    add(&mut state, &w[0..NB * NB]);

    for round in 1..NR {
        shift(&mut state);
        super::cipher_utils::sub(&mut state);
        super::matrix::columns(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
    }

    shift(&mut state);
    super::cipher_utils::sub(&mut state);
    add(&mut state, &w[NR * NB * NB..(NR + 1) * NB * NB]);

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

    add(&mut state, &w[NR * NB * NB..(NR + 1) * NB * NB]);

    for round in (1..NR).rev() {
        super::matrix::inv_columns(&mut state);
        super::cipher_utils::inv_sub(&mut state);
        inv_shift(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
    }

    super::matrix::inv_columns(&mut state);
    super::cipher_utils::inv_sub(&mut state);
    inv_shift(&mut state);
    add(&mut state, &w[0..NB * NB]);

    for i in 0..4 * NB {
        out[i] = state[i / NB][i % NB];
    }
}
