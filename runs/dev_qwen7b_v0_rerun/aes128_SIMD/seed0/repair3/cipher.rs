use crate::aes::{NB, NR};
use crate::keys::add;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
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
    let mut state = [[0u8; NB]; 4];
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

fn sub(state: &mut [[u8; NB]; 4]) {
    let sbox: [u8; 256] = [
        // ... (same as in the C code)
    ];

    for row in 0..4 {
        let row_ptr = state[row].as_mut_ptr();
        unsafe {
            _mm_storeu_si128(row_ptr as *mut __m128i, g_mult_sse(_mm_loadu_si128(row_ptr as *const __m128i), _mm_set1_epi8(sbox[*row_ptr as usize])));
        }
    }
}

fn inv_sub(state: &mut [[u8; NB]; 4]) {
    let rsbox: [u8; 256] = [
        // ... (same as in the C code)
    ];

    for row in 0..4 {
        let row_ptr = state[row].as_mut_ptr();
        unsafe {
            _mm_storeu_si128(row_ptr as *mut __m128i, g_mult_sse(_mm_loadu_si128(row_ptr as *const __m128i), _mm_set1_epi8(rsbox[*row_ptr as usize])));
        }
    }
}
