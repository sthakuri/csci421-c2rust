use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_to_state(in_data);
    add(&mut state, &array_to_state(&w[0]));
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &array_to_state(&w[round * 4 * NB]));
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &array_to_state(&w[NR * 4 * NB]));
    state_to_array(&state, out);
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_to_state(in_data);
    add(&mut state, &array_to_state(&w[NR * 4 * NB]));
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &array_to_state(&w[round * 4 * NB]));
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &array_to_state(&w[0]));
    state_to_array(&state, out);
}

fn array_to_state(arr: &[u8; 4 * NB]) -> [[u8; NB]; 4] {
    arr.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<_>>().try_into().unwrap()
}

fn state_to_array(state: &[[u8; NB]; 4], arr: &mut [u8; 4 * NB]) {
    for i in 0..4 {
        for j in 0..NB {
            arr[i * NB + j] = state[i][j];
        }
    }
}
