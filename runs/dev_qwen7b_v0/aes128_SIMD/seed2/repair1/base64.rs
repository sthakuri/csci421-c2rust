use crate::aes::{NB};
use std::iter;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    for chunk in input.chunks(3) {
        match chunk.len() {
            1 => {
                let octet_a = chunk[0];
                let triple = (octet_a as u32) << 16;
                output[0] = BASE64_TABLE[(triple >> 18) as usize];
                output[1] = BASE64_TABLE[(triple >> 12) as usize];
                output[2] = BASE64_TABLE[0x40];
                output[3] = BASE64_TABLE[0x40];
            }
            2 => {
                let octet_a = chunk[0];
                let octet_b = chunk[1];
                let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8;
                output[0] = BASE64_TABLE[(triple >> 18) as usize];
                output[1] = BASE64_TABLE[(triple >> 12) as usize];
                output[2] = BASE64_TABLE[(triple >> 6) as usize];
                output[3] = BASE64_TABLE[0x40];
            }
            3 => {
                let octet_a = chunk[0];
                let octet_b = chunk[1];
                let octet_c = chunk[2];
                let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;
                output[0] = BASE64_TABLE[(triple >> 18) as usize];
                output[1] = BASE64_TABLE[(triple >> 12) as usize];
                output[2] = BASE64_TABLE[(triple >> 6) as usize];
                output[3] = BASE64_TABLE[triple as usize & 0x3F];
            }
            _ => unreachable!(),
        }
    }

    let padding = (3 - (len % 3)) % 3;
    for _ in 0..padding {
        output[output_len - 1 - _] = b'=';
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
            carry = 0x1B;
        } else {
            carry = 0;
        }
        result = (result << 1) | carry;
        multiplier >>= 1;
    }
    result as u8
}

pub fn g_mult_sse(first: &[u8; 16], second: &[u8; 16]) -> [u8; 16] {
    let mut result = [0u8; 16];
    let mut carry = [0u8; 16];
    let mut multiplier = second.iter().copied();

    for _ in 0..8 {
        for j in 0..16 {
            if multiplier.next().unwrap_or(0) & 1 != 0 {
                let part = result.iter().zip(first.iter()).map(|(&a, &b)| a ^ b).collect::<Vec<_>>();
                result.copy_from_slice(&part);
            }
            carry = result.iter().map(|&x| if x & 0x80 == 0x80 { 0x1B } else { 0 }).collect::<Vec<_>>();
            result = result.iter().map(|&x| x << 1).collect::<Vec<_>>();
            result.iter_mut().zip(carry.iter()).for_each(|(r, c)| *r |= c);
        }
        first.rotate_left(1);
    }

    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            &state[0][c..c + 1],
            &state[1][c..c + 1],
            &state[2][c..c + 1],
            &state[3][c..c + 1],
        ];

        let res = [
            g_mult_sse(col[0], &g_mult_sse_byte(2, col[0][0]).to_le_bytes()),
            g_mult_sse(col[1], &g_mult_sse_byte(3, col[1][0]).to_le_bytes()),
            g_mult_sse(col[2], &col[2][0].to_le_bytes()),
            g_mult_sse(col[3], &g_mult_sse_byte(3, col[3][0]).to_le_bytes()),
        ];

        for i in 0..4 {
            temp_state[i][c] = res[i][0];
        }
    }

    for i in 0..4 {
        for c in 0..NB {
            state[i][c] = temp_state[i][c];
        }
    }
}
