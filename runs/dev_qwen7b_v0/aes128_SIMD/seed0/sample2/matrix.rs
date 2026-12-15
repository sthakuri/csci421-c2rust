use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        let mut temp = 0;
        for i in 0..4 {
            temp = (temp << 8) | state[i][c] as u32;
        }

        let new_column = g_mult_sse(
            _mm_set1_epi32(temp),
            _mm_set1_epi32(0x02),
        );

        for i in 0..4 {
            state[i][c] = (new_column.extract(i) & 0xFF) as u8;
        }
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        let mut temp = 0;
        for i in 0..4 {
            temp = (temp << 8) | state[i][c] as u32;
        }

        let new_column = g_mult_sse(
            _mm_set1_epi32(temp),
            _mm_set1_epi32(0x0e),
        );

        for i in 0..4 {
            state[i][c] = (new_column.extract(i) & 0xFF) as u8;
        }
    }
}
