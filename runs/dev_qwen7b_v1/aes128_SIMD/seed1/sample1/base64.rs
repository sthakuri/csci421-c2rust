use crate::aes::{NB};
use std::arch::x86_64::__m128i;
use std::str;

pub static BASE64_TABLE: &'static str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let sbox: [u8; 256] = [
        0x52, 0x09, 0x6A, 0xD5, 0x30, 0x36, 0xA5, 0x38, 0xBF, 0x40, 0xA3, 0x9E, 0x81, 0xF3, 0xD7, 0xFB,
        // ... (rest of the sbox array)
    ];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len.then(|| input[i]).unwrap_or(0);
        let octet_b = i + 1 < len.then(|| input[i + 1]).unwrap_or(0);
        let octet_c = i + 2 < len.then(|| input[i + 2]).unwrap_or(0);

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE.chars().nth((triple >> 18 & 0x3F) as usize).unwrap() as u8;
        output[j + 1] = BASE64_TABLE.chars().nth((triple >> 12 & 0x3F) as usize).unwrap() as u8;
        output[j + 2] = BASE64_TABLE.chars().nth((triple >> 6 & 0x3F) as usize).unwrap() as u8;
        output[j + 3] = BASE64_TABLE.chars().nth(triple & 0x3F as usize).unwrap() as u8;

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[len + k] = b'=';
    }

    unsafe { str::from_utf8_unchecked(&output).to_string() }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let mut vec_first = _mm_set1_epi8(first);
    for i in 0..8 {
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
    let mut vec_first = first;
    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let masked_vec_first = _mm_and_si128(vec_first, mask);
        p = _mm_xor_si128(p, masked_vec_first);
        vec_first = _mm_slli_si128(vec_first, 1);
        second = _mm_srli_si128(second, 1);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];
    for c in 0..NB {
        temp_state[c] = g_mult_sse_byte(0x02, state[0][c]) ^ g_mult_sse_byte(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        temp_state[NB + c] = state[0][c] ^ g_mult_sse_byte(0x02, state[1][c]) ^ g_mult_sse_byte(0x03, state[2][c]) ^ state[3][c];
        temp_state[2 * NB + c] = state[0][c] ^ state[1][c] ^ g_mult_sse_byte(0x02, state[2][c]) ^ g_mult_sse_byte(0x03, state[3][c]);
        temp_state[3 * NB + c] = g_mult_sse_byte(0x03, state[0][c]) ^ state[1][c] ^ state[2][c] ^ g_mult_sse_byte(0x02, state[3][c]);
    }
    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<_>>());
}
