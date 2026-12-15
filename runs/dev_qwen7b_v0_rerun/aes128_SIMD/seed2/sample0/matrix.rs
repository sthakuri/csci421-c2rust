use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        for r in 0..4 {
            temp_state[r][c] = g_mult_sse_byte(state[r][c], 0x02) ^
                               g_mult_sse_byte(state[(r + 1) % 4][c], 0x03) ^
                               state[(r + 2) % 4][c] ^
                               state[(r + 3) % 4][c];
        }
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        for r in 0..4 {
            temp_state[r][c] = g_mult_sse_byte(state[r][c], 0x0E) ^
                               g_mult_sse_byte(state[(r + 1) % 4][c], 0x0B) ^
                               g_mult_sse_byte(state[(r + 2) % 4][c], 0x0D) ^
                               g_mult_sse_byte(state[(r + 3) % 4][c], 0x09);
        }
    }
    state.copy_from_slice(&temp_state);
}
