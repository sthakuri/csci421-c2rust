use crate::aes::{NB};
use std::arch::x86_64::__m128i;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len + 1);

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        let octet_b = if i + 1 < len { input[i + 1] } else { 0 };
        let octet_c = if i + 2 < len { input[i + 2] } else { 0 };

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output.push(BASE64_TABLE[(triple >> 18) as usize] as char);
        output.push(BASE64_TABLE[(triple >> 12) as usize] as char);
        output.push(BASE64_TABLE[(triple >> 6) as usize] as char);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize] as char);

        i += 3;
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output.pop();
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let mut vec_first = _mm_set1_epi8(first);
    for _ in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set {
            first ^= 0x1b;
        }

        second >>= 1;
        vec_first = _mm_set1_epi8(first);
    }

    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    let mut hi_bit_set;
    for _ in 0..8 {
        let mut vec_p_part = _mm_setzero_si128();
        if second & 1 == 1 {
            vec_p_part = _mm_xor_si128(vec_p_part, first);
        }

        hi_bit_set = first & 0x80;
        first = _mm_slli_epi8(first, 1);

        if hi_bit_set {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1b));
        }

        second = _mm_srli_epi8(second, 1);
        p = _mm_or_si128(p, vec_p_part);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        let a = _mm_set1_epi8(g_mult_sse_byte(state[0][c], 2) ^ g_mult_sse_byte(state[1][c], 3) ^ state[2][c] ^ state[3][c]);
        let b = _mm_set1_epi8(state[0][c] ^ g_mult_sse_byte(state[1][c], 2) ^ g_mult_sse_byte(state[2][c], 3) ^ state[3][c]);
        let c = _mm_set1_epi8(state[0][c] ^ state[1][c] ^ g_mult_sse_byte(state[2][c], 2) ^ g_mult_sse_byte(state[3][c], 3));
        let d = _mm_set1_epi8(g_mult_sse_byte(state[0][c], 3) ^ state[1][c] ^ state[2][c] ^ g_mult_sse_byte(state[3][c], 2));

        temp_state[0][c] = _mm_extract_epi8(a, 0) as u8;
        temp_state[1][c] = _mm_extract_epi8(b, 0) as u8;
        temp_state[2][c] = _mm_extract_epi8(c, 0) as u8;
        temp_state[3][c] = _mm_extract_epi8(d, 0) as u8;
    }
    state.copy_from_slice(&temp_state);
}
