use crate::aes::{NB};
use std::arch::x86_64::__m128i;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: [&str; 64] = [
        "A", "B", "C", "D", "E", "F", "G", "H",
        "I", "J", "K", "L", "M", "N", "O", "P",
        "Q", "R", "S", "T", "U", "V", "W", "X",
        "Y", "Z", "a", "b", "c", "d", "e", "f",
        "g", "h", "i", "j", "k", "l", "m", "n",
        "o", "p", "q", "r", "s", "t", "u", "v",
        "w", "x", "y", "z", "0", "1", "2", "3",
        "4", "5", "6", "7", "8", "9", "+", "/"
    ];

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let base64_table_bytes: &[u8] = BASE64_TABLE.iter().flat_map(|s| s.as_bytes()).collect();

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] : 0;
        let octet_b = i < len as usize + 1 ? input[i + 1] : 0;
        let octet_c = i < len as usize + 2 ? input[i + 2] : 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = base64_table_bytes[(triple >> 18) as usize];
        output[j + 1] = base64_table_bytes[(triple >> 12) as usize];
        output[j + 2] = base64_table_bytes[(triple >> 6) as usize];
        output[j + 3] = base64_table_bytes[(triple & 0x3F) as usize];

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    String::from_utf8(output).unwrap()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1b;
        }
        second >>= 1;
    }
    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut temp_first = first;
    for _ in 0..8 {
        if _mm_movemask_epi8(_mm_cmpeq_epi8(second, _mm_set1_epi8(1))) != 0 {
            result = _mm_xor_si128(result, temp_first);
        }
        let hi_bit_set = _mm_movemask_epi8(_mm_cmpeq_epi8(temp_first, _mm_set1_epi8(0x80)));
        temp_first = _mm_slli_epi16(temp_first, 1);
        if hi_bit_set != 0 {
            temp_first = _mm_xor_si128(temp_first, _mm_set1_epi16(0x1b));
        }
        second = _mm_srli_epi16(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state: [[u8; NB]; 4] = Default::default();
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
