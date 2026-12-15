use crate::aes::{NB};
use std::arch::x86_64::*;
use std::mem::MaybeUninit;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len + 1);

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output.push(BASE64_TABLE[(triple >> 18) as usize] as char);
        output.push(BASE64_TABLE[(triple >> 12) as usize] as char);
        output.push(BASE64_TABLE[(triple >> 6) as usize] as char);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize] as char);
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output.pop();
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let first_vec = _mm_set1_epi8(first);
    let second_vec = _mm_set1_epi8(second);
    let result_vec = g_mult_sse(first_vec, second_vec);
    unsafe { _mm_cvtsi128_si32(result_vec) } as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();

    for _ in 0..8 {
        let bit = _mm_and_si128(second, _mm_set1_epi8(1));
        result = _mm_add_epi8(result, _mm_mullo_epi8(bit, first));

        let carry_out = _mm_srli_epi16(_mm_andnot_si128(bit, first), 7);
        carry = _mm_or_si128(carry_out, _mm_slli_epi16(carry, 1));
        second = _mm_srli_epi8(second, 1);
    }

    _mm_add_epi8(result, carry)
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let sbox: [u8; 256] = [
        // ... (same as in the C code)
    ];

    for col in 0..NB {
        let temp0 = _mm_setzero_si128();
        let temp1 = _mm_setzero_si128();
        let temp2 = _mm_setzero_si128();
        let temp3 = _mm_setzero_si128();

        for row in 0..4 {
            let row_bytes = state[row][col];
            let sboxed_value = _mm_set1_epi8(sbox[row_bytes as usize]);
            match row {
                0 => temp0 = _mm_xor_si128(temp0, sboxed_value),
                1 => temp1 = _mm_xor_si128(temp1, sboxed_value),
                2 => temp2 = _mm_xor_si128(temp2, sboxed_value),
                3 => temp3 = _mm_xor_si128(temp3, sboxed_value),
                _ => {}
            }
        }

        state[0][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp0, _mm_set1_epi8(2))) } as u8;
        state[1][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp1, _mm_set1_epi8(2))) } as u8;
        state[2][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp2, _mm_set1_epi8(2))) } as u8;
        state[3][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp3, _mm_set1_epi8(2))) } as u8;
    }
}
