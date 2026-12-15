use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut temp = _mm_setzero_si128();
        for r in 0..4 {
            temp = _mm_xor_si128(
                temp,
                _mm_mullo_epi8(
                    _mm_set1_epi8(g_mult_sse_byte(0x02, state[r][c]), state[r][c]),
                    _mm_set1_epi8(g_mult_sse_byte(0x03, state[r][c]), state[r][c])
                )
            );
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(_mm_add_epi8(temp, _mm_set1_epi8(state[r][c])), 0) as u8;
        }
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut temp = _mm_setzero_si128();
        for r in 0..4 {
            temp = _mm_xor_si128(
                temp,
                _mm_mullo_epi8(
                    _mm_set1_epi8(g_mult_sse_byte(0x0e, state[r][c]), state[r][c]),
                    _mm_set1_epi8(g_mult_sse_byte(0x0b, state[r][c]), state[r][c])
                )
            );
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(_mm_add_epi8(temp, _mm_set1_epi8(state[r][c])), 0) as u8;
        }
    }
}
