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
    const RCON: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

    let mut temp = [0u8; 4];
    let mut i = 0;
    while i < NK * 4 {
        w[i..i + 4].copy_from_slice(&key[i..i + 4]);
        i += 4;
    }

    while i < NB * (NR + 1) * 4 {
        temp.copy_from_slice(&w[i - 4..i]);
        if i % (NK * 4) == 0 {
            temp.rotate_right(1);
            for t in temp.iter_mut() {
                *t = crate::cipher_utils::sbox[*t as usize];
            }
            temp[0] ^= RCON[i / (NK * 4)];
        } else if NK > 6 && i % (NK * 4) == 4 {
            for t in temp.iter_mut() {
                *t = crate::cipher_utils::sbox[*t as usize];
            }
        }

        for j in 0..4 {
            w[i + j] = w[i - NK * 4 + j] ^ temp[j];
        }
        i += 4;
    }
}
