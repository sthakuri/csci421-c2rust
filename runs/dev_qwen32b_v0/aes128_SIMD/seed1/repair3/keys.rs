use crate::aes::{NB, NR, NK};
use crate::cipher_utils::g_mult;

pub fn add(state: &mut [[u8; NB]; NB], round_key: &[[u8; NB]; NB]) {
    for i in 0..NB {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    w.fill(0);

    for i in 0..(NK * 4) {
        w[i] = key[i];
    }

    let mut temp = [0u8; 4];
    for i in NK..(NB * (NR + 1)) {
        temp.copy_from_slice(&w[(i - 1) * 4..i * 4]);

        if i % NK == 0 {
            temp.rotate_right(1);
            for j in 0..4 {
                temp[j] = crate::aes::SBOX[temp[j] as usize];
            }
            temp[0] ^= crate::aes::RCON[i / NK];
        } else if NK > 6 && i % NK == 4 {
            for j in 0..4 {
                temp[j] = crate::aes::SBOX[temp[j] as usize];
            }
        }

        for j in 0..4 {
            w[i * 4 + j] = w[(i - NK) * 4 + j] ^ temp[j];
        }
    }
}
