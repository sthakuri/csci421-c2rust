use crate::aes::{NB};
use std::str;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];
    let mut j = 0;

    for i in (0..len).step_by(3) {
        let octet_a = i + 1 < len then input[i] else 0;
        let octet_b = i + 2 < len then input[i + 1] else 0;
        let octet_c = i + 3 < len then input[i + 2] else 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        output[j + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[j + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[j + 3] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 4;
    }

    for k in (0..(3 - (len % 3)) % 3).rev() {
        output[j - 1 - k] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut multiplier = second as u16;
    for _ in 0..8 {
        if (multiplier & 1) != 0 {
            result ^= first as u16;
        }
        if result & 0x80 != 0 {
            carry = 0x1b;
        } else {
            carry = 0;
        }
        result = (result << 1) | carry;
        multiplier >>= 1;
    }
    result as u8
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut column = [0u8; 4];
        for r in 0..4 {
            column[r] = g_mult_sse_byte(state[r][c], 0x02) ^
                        g_mult_sse_byte(state[(r + 1) % 4][c], 0x03) ^
                        state[(r + 2) % 4][c] ^
                        state[(r + 3) % 4][c];
        }
        temp_state[c].copy_from_slice(&column);
    }
    state.copy_from_slice(&temp_state);
}
