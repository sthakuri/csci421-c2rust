use crate::aes::{NB, NR};
use std::arch::x86_64::*;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut col = [_mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128()];
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c]);
            col[0] = _mm_xor_si128(col[0], _mm_mullo_epi8(value, _mm_set1_epi8(0x02)));
            col[1] = _mm_xor_si128(col[1], _mm_mullo_epi8(value, _mm_set1_epi8(0x03)));
            col[2] = _mm_xor_si128(col[2], value);
            col[3] = _mm_xor_si128(col[3], _mm_mullo_epi8(value, _mm_set1_epi8(0x02)));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(col[r % 4], 0) as u8;
        }
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut col = [_mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128()];
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c]);
            col[0] = _mm_xor_si128(col[0], _mm_mullo_epi8(value, _mm_set1_epi8(0x0E)));
            col[1] = _mm_xor_si128(col[1], _mm_mullo_epi8(value, _mm_set1_epi8(0x0B)));
            col[2] = _mm_xor_si128(col[2], _mm_mullo_epi8(value, _mm_set1_epi8(0x0D)));
            col[3] = _mm_xor_si128(col[3], _mm_mullo_epi8(value, _mm_set1_epi8(0x09)));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(col[r % 4], 0) as u8;
        }
    }
}
