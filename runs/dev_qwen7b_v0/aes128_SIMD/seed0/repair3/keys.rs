use crate::aes::{NB, NR, NK};
use crate::cipher_utils::g_mult;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let rcon = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

    let mut i = 0;
    while i < 4 * NK {
        w[i] = key[i];
        w[i + 1] = key[i + 1];
        w[i + 2] = key[i + 2];
        w[i + 3] = key[i + 3];
        i += 4;
    }

    while i < 4 * NB * (NR + 1) {
        let t = if i % (4 * NK) == 0 {
            let t = w[i - 4] ^ rcon[i / (4 * NK)];
            let t = g_mult(t, 0x02) ^ g_mult(g_mult(t, 0x02), 0x03);
            let t = g_mult(g_mult(g_mult(t, 0x02), 0x03), 0x02) ^ g_mult(g_mult(g_mult(g_mult(t, 0x02), 0x03), 0x02), 0x03) ^ g_mult(g_mult(g_mult(g_mult(g_mult(t, 0x02), 0x03), 0x02), 0x03), 0x02);
            t
        } else {
            w[i - 4]
        };

        w[i] = w[i - 4] ^ t;
        w[i + 1] = w[i - 3] ^ t;
        w[i + 2] = w[i - 2] ^ t;
        w[i + 3] = w[i - 1] ^ t;
        i += 4;
    }
}
