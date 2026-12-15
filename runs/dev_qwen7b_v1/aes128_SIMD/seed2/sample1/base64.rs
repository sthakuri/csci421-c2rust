use crate::aes::{NB};
use std::arch::x86_64::__m128i;
use base64;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    base64::encode_config(&input[..len], base64::STANDARD_NO_PAD)
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let a = __m128i::from_i32(first as i32);
    let b = __m128i::from_i32(second as i32);
    let result = g_mult_sse(a, b);
    result.extract::<u8>(0)
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    unsafe {
        // Simulating SSE multiplication using a lookup table approach
        let mut result = _mm_setzero_si128();
        for i in 0..16 {
            let byte = _mm_extract_epi8(first, i);
            let mul_result = _mm_set1_epi8(g_mult(byte, _mm_extract_epi8(second, i)));
            result = _mm_or_si128(result, _mm_and_si128(mul_result, _mm_cmpgt_epi8(_mm_set1_epi8(i), _mm_setzero_si128())));
        }
        result
    }
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let sbox = [0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76];
    unsafe {
        let mut column0 = _mm_setzero_si128();
        let mut column1 = _mm_setzero_si128();
        let mut column2 = _mm_setzero_si128();
        let mut column3 = _mm_setzero_si128();

        for i in 0..4 {
            let row0 = _mm_set1_epi8(state[0][i]);
            let row1 = _mm_set1_epi8(state[1][i]);
            let row2 = _mm_set1_epi8(state[2][i]);
            let row3 = _mm_set1_epi8(state[3][i]);

            let sbox_row0 = _mm_set1_epi8(sbox[_mm_extract_epi8(row0, 0) as usize]);
            let sbox_row1 = _mm_set1_epi8(sbox[_mm_extract_epi8(row1, 0) as usize]);
            let sbox_row2 = _mm_set1_epi8(sbox[_mm_extract_epi8(row2, 0) as usize]);
            let sbox_row3 = _mm_set1_epi8(sbox[_mm_extract_epi8(row3, 0) as usize]);

            column0 = _mm_or_si128(column0, _mm_and_si128(sbox_row0, _mm_cmpgt_epi8(_mm_set1_epi8(i), _mm_setzero_si128())));
            column1 = _mm_or_si128(column1, _mm_and_si128(sbox_row1, _mm_cmpgt_epi8(_mm_set1_epi8(i), _mm_setzero_si128())));
            column2 = _mm_or_si128(column2, _mm_and_si128(sbox_row2, _mm_cmpgt_epi8(_mm_set1_epi8(i), _mm_setzero_si128())));
            column3 = _mm_or_si128(column3, _mm_and_si128(sbox_row3, _mm_cmpgt_epi8(_mm_set1_epi8(i), _mm_setzero_si128())));
        }

        state[0][0] = _mm_extract_epi8(column0, 0) as u8;
        state[1][0] = _mm_extract_epi8(column1, 0) as u8;
        state[2][0] = _mm_extract_epi8(column2, 0) as u8;
        state[3][0] = _mm_extract_epi8(column3, 0) as u8;

        state[0][1] = _mm_extract_epi8(column0, 1) as u8;
        state[1][1] = _mm_extract_epi8(column1, 1) as u8;
        state[2][1] = _mm_extract_epi8(column2, 1) as u8;
        state[3][1] = _mm_extract_epi8(column3, 1) as u8;

        state[0][2] = _mm_extract_epi8(column0, 2) as u8;
        state[1][2] = _mm_extract_epi8(column1, 2) as u8;
        state[2][2] = _mm_extract_epi8(column2, 2) as u8;
        state[3][2] = _mm_extract_epi8(column3, 2) as u8;

        state[0][3] = _mm_extract_epi8(column0, 3) as u8;
        state[1][3] = _mm_extract_epi8(column1, 3) as u8;
        state[2][3] = _mm_extract_epi8(column2, 3) as u8;
        state[3][3] = _mm_extract_epi8(column3, 3) as u8;
    }
}
