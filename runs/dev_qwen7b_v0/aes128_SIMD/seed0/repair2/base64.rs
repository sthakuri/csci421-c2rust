use crate::aes::{NB};
use std::str;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{__m128i, _mm_or_si128, _mm_and_si128, _mm_cmpeq_epi8, _mm_extract_epi8};

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 12) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 6) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 1;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - 1] = b'=';
        j -= 1;
    }

    unsafe { str::from_utf8_unchecked(&output).to_string() }
}

#[cfg(not(target_arch = "x86_64"))]
pub fn base64_encode(input: &[u8], len: usize) -> String {
    // Fall-back implementation without SSE
    // ...
    unimplemented!()
}

#[cfg(target_arch = "x86_64")]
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

        if hi_bit_set != 0 {
            first ^= 0x1B;
        }

        second >>= 1;
    }

    p
}

#[cfg(target_arch = "x86_64")]
pub fn g_mult_sse(_first: __m128i, _second: __m128i) -> __m128i {
    unimplemented!()
}

#[cfg(target_arch = "x86_64")]
pub fn columns_sse(_state: &mut [[u8; NB]; 4]) {
    unimplemented!()
}
