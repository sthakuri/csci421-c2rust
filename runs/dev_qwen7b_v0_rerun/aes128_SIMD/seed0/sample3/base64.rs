use crate::aes::{NB};
use std::str;
const BASE64_TABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] as u32 : 0;
        i += 1;
        let octet_b = i < len as usize ? input[i] as u32 : 0;
        i += 1;
        let octet_c = i < len as usize ? input[i] as u32 : 0;
        i += 1;

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;

        output[j] = BASE64_TABLE.chars().nth((triple >> 18) as usize).unwrap() as u8;
        j += 1;
        output[j] = BASE64_TABLE.chars().nth((triple >> 12) as usize).unwrap() as u8;
        j += 1;
        output[j] = BASE64_TABLE.chars().nth((triple >> 6) as usize).unwrap() as u8;
        j += 1;
        output[j] = BASE64_TABLE.chars().nth(triple as usize).unwrap() as u8;
        j += 1;
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output[j -= 1] = b'=';
    }

    unsafe { str::from_utf8_unchecked(&output[..output_len]).to_string() }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let first_vec = [first; 4];
    let second_vec = [second; 4];
    let mult_result = g_mult_sse(_mm_loadu_si128(&first_vec as *const _ as *const __m128i), _mm_loadu_si128(&second_vec as *const _ as *const __m128i));
    _mm_extract_epi8(mult_result, 0) as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..8 {
        if _mm_movemask_epi8(_mm_cmpeq_epi8(second, _mm_set1_epi8(1))) & 1 << i != 0 {
            result = _mm_or_si128(result, g_mult_sse_byte(_mm_extract_epi8(first, i) as u8, 0x01).into());
        }
        first = _mm_slli_epi16(first, 1);
        if _mm_movemask_epi8(_mm_and_si128(first, _mm_set1_epi16(0x8000))) & 1 << i != 0 {
            first = _mm_xor_si128(first, 0x1b.into());
        }
        second = _mm_srli_epi16(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut column = _mm_setzero_si128();
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c] as i8);
            column = _mm_or_si128(column, g_mult_sse(value, _mm_set1_epi8(0x02)).or(g_mult_sse(value, _mm_set1_epi8(0x03))).or(value).or(g_mult_sse(value, _mm_set1_epi8(0x03))));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(column, r) as u8;
        }
    }
}
