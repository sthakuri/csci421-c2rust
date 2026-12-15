use crate::aes::{NB, NR, NK};
use array_init::array_init;

const SBOX: [u8; 256] = [
    // ... (same as in C code)
];
const RCON: [u8; 11] = [0, 1, 2, 4, 8, 16, 32, 64, 128, 27, 54];

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    for i in 0..NK {
        w[i * 4] = key[i * 4];
        w[i * 4 + 1] = key[i * 4 + 1];
        w[i * 4 + 2] = key[i * 4 + 2];
        w[i * 4 + 3] = key[i * 4 + 3];
    }
    for i in NK..NB * (NR + 1) {
        if i % NB == 0 {
            let temp = w[(i - 1) * 4];
            let t = array_init::array_init(|j| w[(i - 1) * 4 + j]);
            sub(&mut t);
            add(&mut t, &[
                SBOX[t[0] as usize],
                SBOX[t[1] as usize],
                SBOX[t[2] as usize],
                SBOX[t[3] as usize]
            ]);
            add(&mut t, &[
                RCON[i / NB],
                0,
                0,
                0
            ]);
            w[i * 4] = temp ^ t[0];
            w[i * 4 + 1] = t[1];
            w[i * 4 + 2] = t[2];
            w[i * 4 + 3] = t[3];
        } else if NK > 6 && i % NB == 4 {
            let temp = w[(i - 1) * 4];
            let t = array_init::array_init(|j| w[(i - 1) * 4 + j]);
            sub(&mut t);
            add(&mut t, &[
                SBOX[t[0] as usize],
                SBOX[t[1] as usize],
                SBOX[t[2] as usize],
                SBOX[t[3] as usize]
            ]);
            w[i * 4] = temp ^ t[0] ^ t[1] ^ t[2] ^ t[3];
            w[i * 4 + 1] = t[1];
            w[i * 4 + 2] = t[2];
            w[i * 4 + 3] = t[3];
        } else {
            w[i * 4] = w[(i - 1) * 4] ^ w[(i - NB) * 4];
            w[i * 4 + 1] = w[(i - 1) * 4 + 1] ^ w[(i - NB) * 4 + 1];
            w[i * 4 + 2] = w[(i - 1) * 4 + 2] ^ w[(i - NB) * 4 + 2];
            w[i * 4 + 3] = w[(i - 1) * 4 + 3] ^ w[(i - NB) * 4 + 3];
        }
    }
}
