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
    let mut j = 0;
    let mut temp = [0u8; 16];

    while j < 4 * NK {
        temp[j] = key[j];
        j += 1;
    }

    while j < 4 * NB * (NR + 1) {
        temp[j] = temp[j - 1] ^ temp[j - 4] ^ crate::cipher_utils::g_mult(temp[j - 4], crate::aes::Rcon[j / 4 - 1]);
        j += 1;
    }

    for j in 0..4 * NK {
        w[i] = temp[j];
        i += 1;
    }

    while i < 4 * NB * (NR + 1) {
        temp[j] = temp[j - 1] ^ temp[j - 4];
        w[i] = temp[j];
        i += 1;
        j += 1;
    }
}
