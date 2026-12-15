use crate::aes::{NB};
use std::arch::x86_64::__m128i;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &'static str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        let octet_b = if i + 1 < len { input[i + 1] } else { 0 };
        let octet_c = if i + 2 < len { input[i + 2] } else { 0 };

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE.as_bytes()[((triple >> 18) & 0x3F) as usize];
        output[j + 1] = BASE64_TABLE.as_bytes()[((triple >> 12) & 0x3F) as usize];
        output[j + 2] = BASE64_TABLE.as_bytes()[((triple >> 6) & 0x3F) as usize]; 
        output[j + 3] = BASE64_TABLE.as_bytes()[triple as usize & 0x3F]; 

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[--j] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first as u16;
    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }

        hi_bit_set = first & 0x8000;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1B00;
        }

        second >>= 1;
    }

    p as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    let mut hi_bit_set;
    let mut first_vec = _mm_add_epi16(_mm_mullo_epi16(first, second), _mm_slli_si128(second, 1));
    for _ in 0..8 {
        p = _mm_or_si128(p, _mm_and_si128(_mm_cmpgt_epi16(first_vec, _mm_setzero_si128()), _mm_set1_epi16(0x1B00)));
        hi_bit_set = _mm_movemask_epi8(_mm_cmpeq_epi16(first_vec, _mm_setzero_si128()));
        first_vec = _mm_add_epi16(first_vec, _mm_slli_si128(first_vec, 1));
        if hi_bit_set & 0x8000 != 0 {
            first_vec = _mm_xor_si128(first_vec, _mm_set1_epi16(0x1B00));
        }
        second = _mm_srli_epi16(second, 1);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = unsafe { _mm_loadu_si128(state_ptr(c)) };
        let g_mult_col = g_mult_sse(col, _mm_set1_epi16(0x0203));
        let shifted_col = _mm_srli_si128(g_mult_col, 1);
        let g_mult_col2 = g_mult_sse(shifted_col, _mm_set1_epi16(0x0203));
        let shifted_col2 = _mm_srli_si128(g_mult_col2, 1);
        let g_mult_col3 = g_mult_sse(shifted_col2, _mm_set1_epi16(0x0203));
        let shifted_col3 = _mm_srli_si128(g_mult_col3, 1);
        temp_state[0][c] = _mm_extract_epi16(shifted_col, 0) ^ _mm_extract_epi16(g_mult_col2, 1) ^ _mm_extract_epi16(shifted_col2, 2) ^ _mm_extract_epi16(g_mult_col3, 3);
        temp_state[1][c] = _mm_extract_epi16(g_mult_col, 0) ^ _mm_extract_epi16(shifted_col, 1) ^ _mm_extract_epi16(g_mult_col2, 2) ^ _mm_extract_epi16(shifted_col2, 3);
        temp_state[2][c] = _mm_extract_epi16(shifted_col, 0) ^ _mm_extract_epi16(g_mult_col, 1) ^ _mm_extract_epi16(shifted_col2, 2) ^ _mm_extract_epi16(g_mult_col3, 3);
        temp_state[3][c] = _mm_extract_epi16(g_mult_col2, 0) ^ _mm_extract_epi16(shifted_col2, 1) ^ _mm_extract_epi16(g_mult_col, 2) ^ _mm_extract_epi16(shifted_col3, 3);
    }
    state.copy_from_slice(&temp_state);
}
