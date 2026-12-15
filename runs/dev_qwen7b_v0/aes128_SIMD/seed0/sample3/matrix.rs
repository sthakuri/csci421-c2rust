use crate::aes::{NB, NR};
pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(&state[0][c] as *const _ as *const __m128i);
        let g_mult_02 = g_mult_sse(col, _mm_set1_epi8(0x02));
        let g_mult_03 = g_mult_sse(col, _mm_set1_epi8(0x03));
        temp_state[0][c] = _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1);
        temp_state[1][c] = _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 1);
        temp_state[2][c] = _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1) ^ _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0);
        temp_state[3][c] = _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1) ^ _mm_extract_epi8(g_mult_02, 0);
    }
    state.copy_from_slice(&temp_state);
}
pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(&state[0][c] as *const _ as *const __m128i);
        let g_mult_0e = g_mult_sse(col, _mm_set1_epi8(0x0E));
        let g_mult_0b = g_mult_sse(col, _mm_set1_epi8(0x0B));
        let g_mult_0d = g_mult_sse(col, _mm_set1_epi8(0x0D));
        let g_mult_09 = g_mult_sse(col, _mm_set1_epi8(0x09));
        temp_state[0][c] = _mm_extract_epi8(g_mult_0e, 0) ^ _mm_extract_epi8(g_mult_0b, 0) ^ _mm_extract_epi8(g_mult_0d, 0) ^ _mm_extract_epi8(g_mult_09, 0);
        temp_state[1][c] = _mm_extract_epi8(g_mult_09, 0) ^ _mm_extract_epi8(g_mult_0e, 0) ^ _mm_extract_epi8(g_mult_0b, 0) ^ _mm_extract_epi8(g_mult_0d, 0);
        temp_state[2][c] = _mm_extract_epi8(g_mult_0d, 0) ^ _mm_extract_epi8(g_mult_09, 0) ^ _mm_extract_epi8(g_mult_0e, 0) ^ _mm_extract_epi8(g_mult_0b, 0);
        temp_state[3][c] = _mm_extract_epi8(g_mult_0b, 0) ^ _mm_extract_epi8(g_mult_0d, 0) ^ _mm_extract_epi8(g_mult_09, 0) ^ _mm_extract_epi8(g_mult_0e, 0);
    }
    state.copy_from_slice(&temp_state);
}
