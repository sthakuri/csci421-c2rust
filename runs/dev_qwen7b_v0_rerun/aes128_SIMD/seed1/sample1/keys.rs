use crate::aes::{NB, NR, NK};
use std::mem::transmute;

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
        let temp = [
            w[i - 4 * NB],
            w[i - 4 * NB + 1],
            w[i - 4 * NB + 2],
            w[i - 4 * NB + 3],
        ];
        let mut next_word = [0; 4];

        if i % (4 * NK) == 0 {
            let mut t = g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01);
            t ^= transmute::<u8, u32>(RCON[i / (4 * NK)]).to_le_bytes()[0];
            next_word = [
                g_mult(t, 0x02) ^ temp[1],
                g_mult(t, 0x03) ^ temp[2],
                g_mult(t, 0x01) ^ temp[3],
                g_mult(t, 0x01) ^ temp[0],
            ];
        } else if NK > 6 && i % (4 * NK) == 4 {
            next_word = [
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
            ];
        } else {
            next_word = [
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
                g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x01) ^ g_mult(temp[3], 0x01),
            ];
        }

        for j in 0..4 {
            w[i + j] = next_word[j];
        }

        i += 4;
    }
}
