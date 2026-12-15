use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

const SBOX: &[u8; 256] = &[
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... (rest of the sbox values)
];

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_sse_byte(0x02, state[0][c]) ^
                           g_mult_sse_byte(0x03, state[1][c]) ^
                           state[2][c] ^
                           state[3][c];
        temp_state[1][c] = state[0][c] ^
                           g_mult_sse_byte(0x02, state[1][c]) ^
                           g_mult_sse_byte(0x03, state[2][c]) ^
                           state[3][c];
        temp_state[2][c] = state[0][c] ^
                           state[1][c] ^
                           g_mult_sse_byte(0x02, state[2][c]) ^
                           g_mult_sse_byte(0x03, state[3][c]);
        temp_state[3][c] = g_mult_sse_byte(0x03, state[0][c]) ^
                           state[1][c] ^
                           state[2][c] ^
                           g_mult_sse_byte(0x02, state[3][c]);
    }
    state.copy_from_slice(&temp_state);
}

fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    g_mult_sse(_mm_set1_epi8(first), _mm_set1_epi8(second)).extract(0)
}

fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..8 {
        let hi_bit_set = _mm_test_epi8(first, _mm_set1_epi8(0x80));
        first = _mm_slli_epi8(first, 1);
        if _mm_movemask_epi8(hi_bit_set).ne(0) {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1B));
        }
        let mask = _mm_and_si128(_mm_set1_epi8(1), second);
        let temp = if _mm_movemask_epi8(mask).ne(0) {
            _mm_xor_si128(result, first)
        } else {
            result
        };
        result = _mm_srli_si128(temp, i);
        second = _mm_srli_epi8(second, 1);
    }
    result
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_sse_byte(0x0E, state[0][c]) ^
                           g_mult_sse_byte(0x0B, state[1][c]) ^
                           g_mult_sse_byte(0x0D, state[2][c]) ^
                           g_mult_sse_byte(0x09, state[3][c]);
        temp_state[1][c] = g_mult_sse_byte(0x09, state[0][c]) ^
                           g_mult_sse_byte(0x0E, state[1][c]) ^
                           g_mult_sse_byte(0x0B, state[2][c]) ^
                           g_mult_sse_byte(0x0D, state[3][c]);
        temp_state[2][c] = g_mult_sse_byte(0x0D, state[0][c]) ^
                           g_mult_sse_byte(0x09, state[1][c]) ^
                           g_mult_sse_byte(0x0E, state[2][c]) ^
                           g_mult_sse_byte(0x0B, state[3][c]);
        temp_state[3][c] = g_mult_sse_byte(0x0B, state[0][c]) ^
                           g_mult_sse_byte(0x0D, state[1][c]) ^
                           g_mult_sse_byte(0x09, state[2][c]) ^
                           g_mult_sse_byte(0x0E, state[3][c]);
    }
    state.copy_from_slice(&temp_state);
}
