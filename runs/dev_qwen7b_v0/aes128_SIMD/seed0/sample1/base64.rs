use crate::aes::{NB};
use std::arch::x86_64::__m128i;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0; output_len];

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output.push(BASE64_TABLE[(triple >> 18) as usize]);
        output.push(BASE64_TABLE[(triple >> 12) as usize]);
        output.push(BASE64_TABLE[(triple >> 6) as usize]); 
        output.push(BASE64_TABLE[triple as usize]); 
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output.pop();
    }

    unsafe { String::from_utf8_unchecked(output) }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    g_mult_sse(_mm_set1_epi8(first), _mm_set1_epi8(second)).extract(0)
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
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

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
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
