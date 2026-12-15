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

        output[0] = BASE64_TABLE[(triple >> 18) as usize];
        output[1] = BASE64_TABLE[(triple >> 12) as usize];
        output[2] = BASE64_TABLE[(triple >> 6) as usize];
        output[3] = BASE64_TABLE[(triple & 0x3F) as usize];

        if i <= len {
            output[4] = BASE64_TABLE[(triple >> 18) as usize];
            output[5] = BASE64_TABLE[(triple >> 12) as usize];
            output[6] = BASE64_TABLE[(triple >> 6) as usize];
            output[7] = BASE64_TABLE[(triple & 0x3F) as usize];
        }
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - k - 1] = b'=';
    }

    unsafe {
        String::from_utf8_unchecked(output)
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut first = first as u32;
    let mut second = second as u32;

    for i in 0..8 {
        if second & 1 == 1 {
            result ^= first;
        }

        if first & 0x80 == 0x80 {
            carry = 0x1B;
        } else {
            carry = 0;
        }

        first = (first << 1) | carry;
        second >>= 1;
    }

    result as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();

    for i in 0..8 {
        if _mm_movemask_epi8(_mm_cmpeq_epi8(second, _mm_set1_epi8((1 << i) as u8))) != 0 {
            result = _mm_xor_si128(result, first);
        }
        let carry = _mm_and_si128(first, _mm_set1_epi8(0x80));
        first = _mm_slli_si128(carry, 1);
        first = _mm_or_si128(first, _mm_set1_epi8(0x1B));
        second = _mm_srli_epi16(second, 1);
    }

    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        let col0 = state[0][c];
        let col1 = state[1][c];
        let col2 = state[2][c];
        let col3 = state[3][c];

        temp_state[0][c] = g_mult_sse_byte(col0, 0x02) ^ g_mult_sse_byte(col1, 0x03) ^ col2 ^ col3;
        temp_state[1][c] = col0 ^ g_mult_sse_byte(col1, 0x02) ^ g_mult_sse_byte(col2, 0x03) ^ col3;
        temp_state[2][c] = col0 ^ col1 ^ g_mult_sse_byte(col2, 0x02) ^ g_mult_sse_byte(col3, 0x03);
        temp_state[3][c] = g_mult_sse_byte(col0, 0x03) ^ col1 ^ col2 ^ g_mult_sse_byte(col3, 0x02);
    }

    state.copy_from_slice(&temp_state);
}
