use crate::aes::{NB, NR, NK};
use crate::cipher_utils::{g_mult, sub};

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut temp = [0u8; 4];
    w.fill(0);
    for i in (0..NK * 4).step_by(16) {
        for j in 0..4 {
            temp[j] = key[i + j];
        }
        for j in 0..4 {
            w[i + j] = temp[j];
            w[i + 4 + j] = temp[j];
            w[i + 8 + j] = temp[j];
            w[i + 12 + j] = temp[j];
        }
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        for j in 0..4 {
            temp[j] = w[4 * (i - 1) + j];
        }
        if i % NK == 0 {
            temp.reverse();
            for j in 0..4 {
                temp[j] = sbox[temp[j] as usize];
            }
            temp[0] ^= crate::aes::RCON[i / NK];
        } else if NK > 6 && i % NK == 4 {
            for j in 0..4 {
                temp[j] = sbox[temp[j] as usize];
            }
        }

        for j in 0..4 {
            temp[j] ^= w[4 * (i - NK) + j];
        }

        for j in 0..4 {
            w[4 * i + j] = temp[j];
        }

        i += 1;
    }
}
