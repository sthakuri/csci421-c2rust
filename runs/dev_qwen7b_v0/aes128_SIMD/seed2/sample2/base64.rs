use crate::aes::{NB};
use std::arch::x86_64::__m128i;
pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] : 0;
        let octet_b = i < len as usize + 1 ? input[i + 1] : 0;
        let octet_c = i < len as usize + 2 ? input[i + 2] : 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE.chars().nth((triple >> 18) as usize).unwrap() as u8;
        output[j + 1] = BASE64_TABLE.chars().nth((triple >> 12) as usize).unwrap() as u8;
        output[j + 2] = BASE64_TABLE.chars().nth((triple >> 6) as usize).unwrap() as u8; 
        output[j + 3] = BASE64_TABLE.chars().nth(triple as usize).unwrap() as u8; 

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);
    for _ in 0..8 {
        if second & 1 != 0 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set != 0 {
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
        let mut vec_p_part = p;
        if _mm_movemask_epi8(_mm_and_si128(second, _mm_set1_epi8(1))) != 0 {
            vec_p_part = _mm_xor_si128(vec_p_part, first);
        }

        hi_bit_set = _mm_movemask_epi8(_mm_and_si128(first, _mm_set1_epi8(0x80)));
        first = _mm_slli_epi8(first, 1);

        if hi_bit_set != 0 {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1b));
        }

        second = _mm_srli_epi8(second, 1);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let temp0 = g_mult_sse(_mm_set1_epi8(0x02), _mm_loadu_si128(&state[0][c * 4..(c + 1) * 4])) ^
                    g_mult_sse(_mm_set1_epi8(0x03), _mm_loadu_si128(&state[1][c * 4..(c + 1) * 4])) ^
                    _mm_loadu_si128(&state[2][c * 4..(c + 1) * 4]) ^
                    _mm_loadu_si128(&state[3][c * 4..(c + 1) * 4]);
        let temp1 = _mm_loadu_si128(&state[0][c * 4..(c + 1) * 4]) ^
                    g_mult_sse(_mm_set1_epi8(0x02), _mm_loadu_si128(&state[1][c * 4..(c + 1) * 4])) ^
                    g_mult_sse(_mm_set1_epi8(0x03), _mm_loadu_si128(&state[2][c * 4..(c + 1) * 4])) ^
                    _mm_loadu_si128(&state[3][c * 4..(c + 1) * 4]);
        let temp2 = _mm_loadu_si128(&state[0][c * 4..(c + 1) * 4]) ^
                    _mm_loadu_si128(&state[1][c * 4..(c + 1) * 4]) ^
                    g_mult_sse(_mm_set1_epi8(0x02), _mm_loadu_si128(&state[2][c * 4..(c + 1) * 4])) ^
                    g_mult_sse(_mm_set1_epi8(0x03), _mm_loadu_si128(&state[3][c * 4..(c + 1) * 4]));
        let temp3 = g_mult_sse(_mm_set1_epi8(0x03), _mm_loadu_si128(&state[0][c * 4..(c + 1) * 4])) ^
                    _mm_loadu_si128(&state[1][c * 4..(c + 1) * 4]) ^
                    _mm_loadu_si128(&state[2][c * 4..(c + 1) * 4]) ^
                    g_mult_sse(_mm_set1_epi8(0x02), _mm_loadu_si128(&state[3][c * 4..(c + 1) * 4]));

        _mm_storeu_si128(&temp_state[0][c * 4..(c + 1) * 4], temp0);
        _mm_storeu_si128(&temp_state[1][c * 4..(c + 1) * 4], temp1);
        _mm_storeu_si128(&temp_state[2][c * 4..(c + 1) * 4], temp2);
        _mm_storeu_si128(&temp_state[3][c * 4..(c + 1) * 4], temp3);
    }
    state.copy_from_slice(&temp_state);
}
