use crate::aes::{NB};
use std::arch::x86_64::*;
use std::ffi::CStr;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len + 1];

    let mut i = 0;
    while i < len {
        let octet_a = if i < len as usize { input[i] } else { 0 };
        let octet_b = if i + 1 < len as usize { input[i + 1] } else { 0 };
        let octet_c = if i + 2 < len as usize { input[i + 2] } else { 0 };

        let triple = ((octet_a as u32) << 16) | ((octet_b as u32) << 8) | (octet_c as u32);

        output[i / 4 * 4] = BASE64_TABLE[(triple >> 18) as usize];
        output[i / 4 * 4 + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[i / 4 * 4 + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[i / 4 * 4 + 3] = BASE64_TABLE[(triple & 0x3F) as usize];

        i += 3;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - k - 1] = b'=';
    }

    unsafe {
        std::str::from_utf8_unchecked_mut(&mut output[..output_len])
            .to_string()
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    g_mult_sse(
        _mm_set1_epi8(first),
        _mm_set1_epi8(second)
    ).0
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();

    for i in 0..8 {
        if (_mm_movemask_epi8(_mm_cmpeq_epi8(second, _mm_set1_epi8((1 << i) as u8)))) & 1 == 1 {
            result = _mm_or_si128(result, _mm_slli_epi8(first, i * 4));
        }
    }

    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_ptr().add(c).cast());
        let temp_col = _mm_or_si128(
            _mm_slli_epi8(col, 4),
            _mm_srli_epi8(col, 4)
        );
        _mm_storeu_si128(temp_state.as_mut_ptr().add(c).cast(), temp_col);
    }
    state.copy_from_slice(&temp_state);
}
