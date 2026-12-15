use crate::aes::{NB, NR};
use crate::keys::add;
use crate::cipher_utils::sub;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[4], in_data[8], in_data[12]],
        [in_data[1], in_data[5], in_data[9], in_data[13]],
        [in_data[2], in_data[6], in_data[10], in_data[14]],
        [in_data[3], in_data[7], in_data[11], in_data[15]]
    ];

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

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state[i][j];
        }
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[4], in_data[8], in_data[12]],
        [in_data[1], in_data[5], in_data[9], in_data[13]],
        [in_data[2], in_data[6], in_data[10], in_data[14]],
        [in_data[3], in_data[7], in_data[11], in_data[15]]
    ];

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

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state[i][j];
        }
    }
}
