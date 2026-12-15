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
        let temp = w[i - 1];
        if i % (4 * NK) == 0 {
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x03);
            temp = g_mult(temp, 0x05);
            temp ^= 0x01;
        } else if NK > 6 && i % (4 * NK) == 4 {
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x03);
        }

        w[i] = w[i - 4 * NK] ^ g_mult(g_mult(g_mult(w[i - 4 * NK], 0x02), 0x02), 0x02) ^ temp;
        i += 1;
    }
}
