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
    let rcon = crate::aes::RCON.as_ref().unwrap().to_vec();

    let mut w_index = 0;

    for i in 0..NK {
        w[w_index] = key[i];
        w[w_index + 1] = key[NK + i];
        w[w_index + 2] = key[2 * NK + i];
        w[w_index + 3] = key[3 * NK + i];
        w_index += 4;
    }

    while w_index < 4 * NB * (NR + 1) {
        let mut t = w[w_index - 4];
        if w_index % (4 * NK) == 0 {
            t = g_mult(t, 0x02);
            t = g_mult(t, 0x03);
            t ^= rcon[w_index / (4 * NK)];
        } else if NK > 6 && (w_index % (4 * NK) == 4) {
            t = g_mult_sse_byte(g_mult_sse_byte(g_mult_sse_byte(t, 0x02), 0x02), 0x02);
        }

        let w_prev = w[w_index - 4];
        w[w_index] = t ^ w_prev;
        w[w_index + 1] = w_prev ^ w[w_index + 1];
        w[w_index + 2] = w_prev ^ w[w_index + 2];
        w[w_index + 3] = w_prev ^ w[w_index + 3];

        w_index += 4;
    }
}
