use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_init::array_init(|_| [0u8; NB]);
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &w[0..4 * NB]);
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_init::array_init(|_| [0u8; NB]);
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[0..4 * NB]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
