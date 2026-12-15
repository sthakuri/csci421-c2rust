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
    let rcon: [u8; 11] = [
        // ... (copy the rcon array from aes.h here)
    ];

    let mut temp: [u8; 16] = [0; 16];
    let mut i = 0;

    while i < 4 * NK {
        w[i] = key[i];
        i += 1;
    }

    while i < 4 * NB * (NR + 1) {
        temp.copy_from_slice(&w[i - 4]);

        if i % (4 * NK) == 0 {
            temp[0] ^= g_mult(rcon[i / (4 * NK)], temp[0]);
            temp[1] ^= g_mult(rcon[i / (4 * NK)], temp[1]);
            temp[2] ^= g_mult(rcon[i / (4 * NK)], temp[2]);
            temp[3] ^= g_mult(rcon[i / (4 * NK)], temp[3]);

            for j in 0..4 {
                let t = temp[j];
                temp[j] = temp[(j + 1) % 4];
                temp[(j + 1) % 4] = temp[(j + 2) % 4];
                temp[(j + 2) % 4] = temp[(j + 3) % 4];
                temp[(j + 3) % 4] = t;
            }

            for j in 0..4 {
                temp[j] ^= g_mult(0x02, temp[j]);
                temp[j + 4] ^= g_mult(0x03, temp[j + 4]);
                temp[j + 8] ^= g_mult(0x02, temp[j + 8]);
                temp[j + 12] ^= g_mult(0x03, temp[j + 12]);
            }
        }

        w[i] = w[i - 4] ^ temp[0];
        w[i + 1] = w[i - 3] ^ temp[1];
        w[i + 2] = w[i - 2] ^ temp[2];
        w[i + 3] = w[i - 1] ^ temp[3];
        i += 4;
    }
}
