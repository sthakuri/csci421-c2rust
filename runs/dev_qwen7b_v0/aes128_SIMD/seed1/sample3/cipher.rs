use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_to_matrix(in_data);
    add(&mut state, &array_to_matrix(&w[..4 * NB]));
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &array_to_matrix(&w[round * 4 * NB..(round + 1) * 4 * NB]));
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &array_to_matrix(&w[NR * 4 * NB..]));
    matrix_to_array(&state, out);
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_to_matrix(in_data);
    add(&mut state, &array_to_matrix(&w[NR * 4 * NB..]));
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &array_to_matrix(&w[round * 4 * NB..(round + 1) * 4 * NB]));
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &array_to_matrix(&w[..4 * NB]));
    matrix_to_array(&state, out);
}

fn array_to_matrix(arr: &[u8]) -> [[u8; NB]; 4] {
    arr.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<_>>().try_into().unwrap()
}

fn matrix_to_array(matrix: &[[u8; NB]; 4], arr: &mut [u8]) {
    for i in 0..NB {
        for j in 0..4 {
            arr[i * 4 + j] = matrix[j][i];
        }
    }
}
