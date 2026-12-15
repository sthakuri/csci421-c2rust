use crate::aes::{NB};
use std::str;
const BASE64_TABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let base64_table_bytes = BASE64_TABLE.as_bytes();

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] : 0;
        let octet_b = i + 1 < len as usize ? input[i + 1] : 0;
        let octet_c = i + 2 < len as usize ? input[i + 2] : 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = base64_table_bytes[(triple >> 18) as usize];
        output[j + 1] = base64_table_bytes[(triple >> 12) as usize];
        output[j + 2] = base64_table_bytes[(triple >> 6) as usize];
        output[j + 3] = base64_table_bytes[(triple & 0x3F) as usize];

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - 1 - k] = b'=';
    }

    unsafe {
        str::from_utf8_unchecked(&output).to_string()
    }
}
pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let first = i32::from(first);
    let second = i32::from(second);
    let result = first.wrapping_mul(second) & 0xFF;
    result as u8
}
pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();
    for _ in 0..8 {
        let byte = _mm_extract_epi8(first, 0);
        let temp = _mm_mullo_epi8(byte, second);
        result = _mm_add_epi8(result, temp);
        carry = _mm_or_si128(carry, _mm_and_si128(_mm_srai_epi16(temp, 7), _mm_set1_epi8(0x1B)));
        first = _mm_srli_si128(first, 1);
    }
    result = _mm_add_epi8(result, carry);
    result = _mm_and_si128(result, _mm_set1_epi8(0xFF));
    result
}
pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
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
