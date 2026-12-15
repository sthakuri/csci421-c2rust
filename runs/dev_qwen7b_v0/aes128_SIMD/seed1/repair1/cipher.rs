use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state = [
        [in_data[0], in_data[4], in_data[8], in_data[12]],
        [in_data[1], in_data[5], in_data[9], in_data[13]],
        [in_data[2], in_data[6], in_data[10], in_data[14]],
        [in_data[3], in_data[7], in_data[11], in_data[15]]
    ];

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

    out.copy_from_slice(
        &[
            state[0][0], state[1][0], state[2][0], state[3][0],
            state[0][1], state[1][1], state[2][1], state[3][1],
            state[0][2], state[1][2], state[2][2], state[3][2],
            state[0][3], state[1][3], state[2][3], state[3][3]
        ]
    );
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state = [
        [in_data[0], in_data[4], in_data[8], in_data[12]],
        [in_data[1], in_data[5], in_data[9], in_data[13]],
        [in_data[2], in_data[6], in_data[10], in_data[14]],
        [in_data[3], in_data[7], in_data[11], in_data[15]]
    ];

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

    out.copy_from_slice(
        &[
            state[0][0], state[1][0], state[2][0], state[3][0],
            state[0][1], state[1][1], state[2][1], state[3][1],
            state[0][2], state[1][2], state[2][2], state[3][2],
            state[0][3], state[1][3], state[2][3], state[3][3]
        ]
    );
}
