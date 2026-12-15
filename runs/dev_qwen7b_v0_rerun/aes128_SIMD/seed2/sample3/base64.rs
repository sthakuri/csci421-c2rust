use crate::aes::{NB};
use std::arch::x86_64::__m128i;

const BASE64_TABLE: [u8; 64] = [
    65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
    81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 97, 98, 99, 100, 101, 102,
    103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118,
    119, 120, 121, 122, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 43, 47
];

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len + 1];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        let octet_b = if i + 1 < len { input[i + 1] } else { 0 };
        let octet_c = if i + 2 < len { input[i + 2] } else { 0 };

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        output[j + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[j + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[j + 3] = BASE64_TABLE[triple as usize];

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    output[j] = 0;
    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut a = first;
    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= a;
        }
        a <<= 1;
        if a & 0x100 != 0 {
            a ^= 0x1b;
        }
        second >>= 1;
    }
    result
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut a = first;
    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let masked_a = _mm_and_si128(a, mask);
        result = _mm_xor_si128(result, masked_a);
        a = _mm_slli_epi16(a, 1);
        let hi_bit_set = _mm_and_si128(a, _mm_set1_epi16(0x8000));
        a = _mm_xor_si128(a, hi_bit_set);
        a = _mm_xor_si128(a, _mm_cmpeq_epi16(hi_bit_set, _mm_setzero_si128()));
        second = _mm_srli_epi16(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut column = [0u8; 4];
        for r in 0..4 {
            column[r] = state[r][c];
        }
        column[0] = g_mult_sse_byte(0x02, column[0]) ^ g_mult_sse_byte(0x03, column[1]) ^ column[2] ^ column[3];
        column[1] = column[0] ^ g_mult_sse_byte(0x02, column[1]) ^ g_mult_sse_byte(0x03, column[2]) ^ column[3];
        column[2] = column[0] ^ column[1] ^ g_mult_sse_byte(0x02, column[2]) ^ g_mult_sse_byte(0x03, column[3]);
        column[3] = g_mult_sse_byte(0x03, column[0]) ^ column[1] ^ column[2] ^ g_mult_sse_byte(0x02, column[3]);
        for r in 0..4 {
            state[r][c] = column[r];
        }
    }
}
