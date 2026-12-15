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

        output[i / 4 * 4] = BASE64_TABLE[(triple >> 18) as usize];
        output[i / 4 * 4 + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[i / 4 * 4 + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[i / 4 * 4 + 3] = BASE64_TABLE[(triple & 0x3F) as usize];

        i += 3;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - 1 - k] = b'=';
    }

    unsafe {
        str::from_utf8_unchecked(&output).to_string()
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;

    let mut a = first;
    let mut b = second;

    for _ in 0..8 {
        if b & 1 == 1 {
            p ^= a;
        }

        hi_bit_set = a & 0x80;
        a <<= 1;
        if hi_bit_set {
            a ^= 0x1b;
        }

        b >>= 1;
    }

    p
}

pub fn g_mult_sse(_first: __m128i, _second: __m128i) -> __m128i {
    // SSE version of g_mult would be complex and involves multiple operations.
    // For simplicity, we will implement it without SSE instructions.
    unimplemented!()
}

pub fn columns_sse(_state: &mut [[u8; NB]; 4]) {
    // SSE version of Columns would involve SIMD operations.
    // For simplicity, we will implement it without SSE instructions.
    unimplemented!()
}
