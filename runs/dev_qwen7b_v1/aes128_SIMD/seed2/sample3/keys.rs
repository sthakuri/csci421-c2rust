use crate::aes::{NB, NR, NK};
use std::arch::x86_64::__m128i;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    for i in 0..NK * 4 {
        w[i] = key[i];
    }

    let mut i = NK * 4;
    while i < NB * (NR + 1) {
        let prev_w = &w[(i - 4)..i];
        let mut new_w = [0u8; 4];
        if i % NK == 0 {
            let rcon = &RCON[i / NK];
            new_w[0] = g_mult(rcon[0], prev_w[0]) ^ prev_w[1] ^ prev_w[2] ^ prev_w[3];
            new_w[1] = g_mult(rcon[1], prev_w[1]) ^ prev_w[2] ^ prev_w[3] ^ prev_w[0];
            new_w[2] = g_mult(rcon[2], prev_w[2]) ^ prev_w[3] ^ prev_w[0] ^ prev_w[1];
            new_w[3] = g_mult(rcon[3], prev_w[3]) ^ prev_w[0] ^ prev_w[1] ^ prev_w[2];
        } else if NK > 6 && i % NK == 4 {
            new_w[0] = g_mult_sse_byte(prev_w[0], 0x0E) ^ g_mult_sse_byte(prev_w[1], 0x0B) ^ g_mult_sse_byte(prev_w[2], 0x0D) ^ g_mult_sse_byte(prev_w[3], 0x09);
            new_w[1] = g_mult_sse_byte(prev_w[1], 0x0E) ^ g_mult_sse_byte(prev_w[2], 0x0B) ^ g_mult_sse_byte(prev_w[3], 0x0D) ^ g_mult_sse_byte(prev_w[0], 0x09);
            new_w[2] = g_mult_sse_byte(prev_w[2], 0x0E) ^ g_mult_sse_byte(prev_w[3], 0x0B) ^ g_mult_sse_byte(prev_w[0], 0x0D) ^ g_mult_sse_byte(prev_w[1], 0x09);
            new_w[3] = g_mult_sse_byte(prev_w[3], 0x0E) ^ g_mult_sse_byte(prev_w[0], 0x0B) ^ g_mult_sse_byte(prev_w[1], 0x0D) ^ g_mult_sse_byte(prev_w[2], 0x09);
        } else {
            new_w[0] = g_mult_sse_byte(prev_w[0], 0x02) ^ g_mult_sse_byte(prev_w[1], 0x03) ^ prev_w[2] ^ prev_w[3];
            new_w[1] = g_mult_sse_byte(prev_w[1], 0x02) ^ g_mult_sse_byte(prev_w[2], 0x03) ^ prev_w[3] ^ prev_w[0];
            new_w[2] = g_mult_sse_byte(prev_w[2], 0x02) ^ g_mult_sse_byte(prev_w[3], 0x03) ^ prev_w[0] ^ prev_w[1];
            new_w[3] = g_mult_sse_byte(prev_w[3], 0x02) ^ g_mult_sse_byte(prev_w[0], 0x03) ^ prev_w[1] ^ prev_w[2];
        }
        for j in 0..4 {
            w[i + j] = new_w[j];
        }
        i += 4;
    }
}
