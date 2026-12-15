use crate::aes::{NB, NR, NK};
use crate::cipher_utils::g_mult;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..NB {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let rcon = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
    for i in 0..NK {
        for j in 0..NB {
            w[i * NB + j] = key[i * NB + j];
        }
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        let mut temp = [0u8; NB];
        for j in 0..NB {
            temp[j] = w[(i - 1) * NB + j];
        }

        if i % NK == 0 {
            temp.rotate_left(1);
            for j in 0..NB {
                temp[j] = crate::cipher_utils::sbox[temp[j] as usize];
            }
            temp[0] ^= rcon[i / NK];
        } else if NK > 6 && i % NK == 4 {
            for j in 0..NB {
                temp[j] = crate::cipher_utils::sbox[temp[j] as usize];
            }
        }

        for j in 0..NB {
            w[i * NB + j] = temp[j] ^ w[(i - NK) * NB + j];
        }

        i += 1;
    }
}
