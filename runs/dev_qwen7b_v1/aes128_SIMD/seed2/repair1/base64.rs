use crate::aes::{NB};
use std::arch::x86_64::__m128i;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 12) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 6) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 1;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    unsafe {
        String::from_utf8_unchecked(output.into_iter().take(output_len).collect())
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            result ^= first.rotate_left(i);
        }
        carry = if first & 0x80 == 0x80 { 0x1B } else { 0 };
        first <<= 1;
        second >>= 1;
    }
    result ^ carry
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut hi_bit_set;
    for i in 0..8 {
        if _mm_movemask_epi8(_mm_and_si128(second, _mm_set1_epi8(0x01))) != 0 {
            result = _mm_xor_si128(result, first);
        }
        hi_bit_set = _mm_movemask_epi8(_mm_and_si128(first, _mm_set1_epi8(0x80)));
        first = _mm_slli_si128(first, 1);
        if hi_bit_set != 0 {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1B));
        }
        second = _mm_srli_epi8(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_ptr() as *const __m128i);
        let g_mult_02 = _mm_set1_epi8(0x02);
        let g_mult_03 = _mm_set1_epi8(0x03);
        let col_02 = g_mult_sse(g_mult_02, col);
        let col_03 = g_mult_sse(g_mult_03, col);
        let col_03_col_02 = _mm_xor_si128(col_03, col_02);
        let col_03_col_02_col = _mm_xor_si128(col_03_col_02, col);
        temp_state[0][c] = _mm_extract_epi8(col_03_col_02_col, 0);
        temp_state[1][c] = _mm_extract_epi8(col_02, 0);
        temp_state[2][c] = _mm_extract_epi8(col_03, 0);
        temp_state[3][c] = _mm_extract_epi8(col_03_col_02_col, 4);
    }
    state.copy_from_slice(&temp_state);
}
