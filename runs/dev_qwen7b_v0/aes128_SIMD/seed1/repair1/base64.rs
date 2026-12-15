use crate::aes::{NB};
use std::str;

pub static BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0; output_len];

    let mut i = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] as u32 : 0;
        let octet_b = i + 1 < len as usize ? input[i + 1] as u32 : 0;
        let octet_c = i + 2 < len as usize ? input[i + 2] as u32 : 0;

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;

        output[i / 3 * 4] = BASE64_TABLE[(triple >> 18) as usize];
        output[i / 3 * 4 + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[i / 3 * 4 + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[i / 3 * 4 + 3] = BASE64_TABLE[triple as usize];

        i += 3;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - 1 - k] = b'=';
    }

    unsafe { String::from_utf8_unchecked(output) }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut a = first as u32;
    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= a;
        }
        if a & 0x80 != 0 {
            a = (a << 1) ^ 0x1B;
        } else {
            a <<= 1;
        }
        second >>= 1;
    }
    result as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut a = first;
    for _ in 0..8 {
        result = _mm_xor_si128(result, _mm_and_si128(second, _mm_cmpgt_epi8(a, _mm_setzero_si128())));
        a = _mm_slli_epi8(a, 1);
        a = _mm_xor_si128(a, _mm_cmpeq_epi8(a, _mm_setzero_si128()));
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp = [0u8; 4];
    for c in 0..NB {
        let mut acc = _mm_setzero_si128();
        for r in 0..4 {
            acc = _mm_xor_si128(acc, _mm_mullo_epi8(_mm_set1_epi8(g_mult_sse_byte(c as u8, r as u8)), _mm_loadu_si128(state[r].as_ptr() as *const __m128i)));
        }
        _mm_storeu_si128(state[c].as_mut_ptr() as *mut __m128i, acc);
    }
}
