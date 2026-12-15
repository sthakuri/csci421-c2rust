use crate::aes::{NB};
use std::arch::x86_64::__m128i;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_block(triple: u32) -> [u8; 4] {
    [
        BASE64_TABLE[(triple >> 18) as usize & 0x3F],
        BASE64_TABLE[(triple >> 12) as usize & 0x3F],
        BASE64_TABLE[(triple >> 6) as usize & 0x3F],
        BASE64_TABLE[(triple & 0x3F) as usize],
    ]
}

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len);
    output.push_str(unsafe { std::str::from_utf8_unchecked(&vec![0; output_len]) });

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;
        let encoded_block = encode_block(triple);
        output.copy_within(0..4, i * 4, i * 4);
        for j in 0..4 {
            output.as_mut_vec()[i * 4 + j] = encoded_block[j];
        }
    }

    for _ in (3 - (len % 3)) % 3..4 {
        output.pop();
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first;
    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first = (first << 1) & 0xFF;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }

        second >>= 1;
    }

    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let temp = _mm_cmpeq_epi8(mask, _mm_setzero_si128());
        let select = _mm_movemask_epi8(temp);
        p = _mm_or_si128(p, _mm_and_si128(_mm_set1_epi8(g_mult_sse_byte(_mm_extract_epi8(first, 0), _mm_extract_epi8(second, 0))), _mm_set_epi8(select, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)));
        first = _mm_slli_si128(first, 1);
        second = _mm_srli_si128(second, 1);
    }
    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = unsafe {
            std::mem::transmute::<_, __m128i>(&state[0][c])
        };
        let col_sse = g_mult_sse(col, _mm_set1_epi8(0x02)) ^
                      g_mult_sse(col, _mm_set1_epi8(0x03)) ^
                      col ^
                      g_mult_sse(col, _mm_set1_epi8(0x03));
        temp_state[0][c] = _mm_extract_epi8(col_sse, 0);
        temp_state[1][c] = _mm_extract_epi8(col_sse, 1);
        temp_state[2][c] = _mm_extract_epi8(col_sse, 2);
        temp_state[3][c] = _mm_extract_epi8(col_sse, 3);
    }
    state.copy_from_slice(&temp_state);
}
