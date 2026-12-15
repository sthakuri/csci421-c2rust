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
    let mut i = 0;
    while i < 4 * NK {
        w[i] = key[i];
        i += 1;
    }

    while i < 4 * NB * (NR + 1) {
        let mut temp = [0u8; 4];
        if i % (4 * NK) == 0 {
            let t = w[i - 4 * NK];
            temp[0] = g_mult(t >> 8, 0x02) ^ g_mult(t >> 16, 0x03) ^ g_mult(t >> 24, 0x01) ^ RCON[i / (4 * NK)];
            temp[1] = g_mult(t >> 8, 0x01) ^ g_mult(t >> 16, 0x02) ^ g_mult(t >> 24, 0x03);
            temp[2] = g_mult(t >> 8, 0x03) ^ g_mult(t >> 16, 0x01) ^ g_mult(t >> 24, 0x02);
            temp[3] = g_mult(t >> 8, 0x02) ^ g_mult(t >> 16, 0x03) ^ g_mult(t >> 24, 0x01);
        } else if i % (4 * NK) == 4 {
            temp[0] = g_mult(w[i - 4 * NK], 0x02);
            temp[1] = g_mult(w[i - 4 * NK], 0x01);
            temp[2] = g_mult(w[i - 4 * NK], 0x03);
            temp[3] = g_mult(w[i - 4 * NK], 0x02);
        } else {
            for j in 0..4 {
                temp[j] = w[i - 4 * NK + j];
            }
        }

        for j in 0..4 {
            w[i] = temp[j] ^ w[i - 4];
            i += 1;
        }
    }
}
