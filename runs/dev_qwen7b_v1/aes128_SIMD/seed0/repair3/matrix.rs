use crate::aes::{NB, NR};
use crate::cipher_utils::{g_mult, sub, inv_sub};
use crate::matrix::{columns, inv_columns};
use std::arch::x86_64::*;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_ptr().add(c).cast());
        let temp_col = _mm_or_si128(
            _mm_slli_epi8(col, 4),
            _mm_srli_epi8(col, 4)
        );
        _mm_storeu_si128(temp_state.as_mut_ptr().add(c).cast(), temp_col);
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_ptr().add(c).cast());
        let temp_col = _mm_or_si128(
            _mm_slli_epi8(col, 4),
            _mm_srli_epi8(col, 4)
        );
        _mm_storeu_si128(temp_state.as_mut_ptr().add(c).cast(), temp_col);
    }
    state.copy_from_slice(&temp_state);
}
