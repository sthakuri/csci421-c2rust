use crate::aes::{NB, NR, NK};
use crate::aes::{SBOX, RCON};
use crate::cipher_utils::g_mult;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut temp = [0u8; 4];
    let mut i = 0;
    while i < 4 * NK {
        w[i..i+4].copy_from_slice(&key[i..i+4]);
        i += 4;
    }

    i = NK;
    while i < NB * (NR + 1) {
        temp.copy_from_slice(&w[4 * (i - 1)..4 * (i - 1) + 4]);
        if i % NK == 0 {
            temp.rotate_right(1);
            for j in 0..4 {
                temp[j] = SBOX[temp[j] as usize];
            }
            temp[0] ^= RCON[i / NK];
        } else if NK > 6 && i % NK == 4 {
            for j in 0..4 {
                temp[j] = SBOX[temp[j] as usize];
            }
        }

        for j in 0..4 {
            w[4 * i + j] = w[4 * (i - NK) + j] ^ temp[j];
        }

        i += 1;
    }
}
