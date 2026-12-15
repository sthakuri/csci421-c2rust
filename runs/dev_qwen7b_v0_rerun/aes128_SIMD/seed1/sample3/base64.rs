use crate::aes::{NB};
use std::arch::x86_64::__m128i;

const BASE64_TABLE: &'static str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len + 1];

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

        output[j] = BASE64_TABLE.as_bytes()[((triple >> 18) & 0x3F) as usize];
        j += 1;
        output[j] = BASE64_TABLE.as_bytes()[((triple >> 12) & 0x3F) as usize];
        j += 1;
        output[j] = BASE64_TABLE.as_bytes()[((triple >> 6) & 0x3F) as usize];
        j += 1;
        output[j] = BASE64_TABLE.as_bytes()[(triple & 0x3F) as usize];
        j += 1;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    output[output_len] = 0;
    unsafe { String::from_utf8_unchecked(output) }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    g_mult(first, second)
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    g_mult_sse_byte(first.to_le_bytes()[0], second.to_le_bytes()[0]).into()
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    // SSE implementation is omitted as it involves more complex operations
    // and would require handling SIMD instructions carefully.
    // For simplicity, we'll use the non-SSE version here.
    columns(state);
}

fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        let col = [
            g_mult(0x02, state[0][c]),
            g_mult(0x02, state[1][c]),
            g_mult(0x02, state[2][c]),
            g_mult(0x02, state[3][c]),
        ];
        temp_state[0][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[1][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[2][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
        temp_state[3][c] = col[0] ^ col[1] ^ col[2] ^ col[3];
    }
    state.copy_from_slice(&temp_state);
}
