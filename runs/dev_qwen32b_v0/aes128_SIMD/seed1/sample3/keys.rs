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
    let mut temp = [0u8; 4];
    let mut rcon_index = 1;

    for i in 0..NK {
        w[i * NB..(i + 1) * NB].copy_from_slice(&key[i * NB..(i + 1) * NB]);
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        temp.copy_from_slice(&w[(i - 1) * NB..i * NB]);

        if i % NK == 0 {
            temp.rotate_left(1);
            for j in 0..4 {
                temp[j] = sbox[temp[j] as usize];
            }
            temp[0] ^= rcon[rcon_index];
            rcon_index += 1;
        } else if NK > 6 && i % NK == 4 {
            for j in 0..4 {
                temp[j] = sbox[temp[j] as usize];
            }
        }

        for j in 0..4 {
            w[i * NB + j] = w[(i - NK) * NB + j] ^ temp[j];
        }

        i += 1;
    }
}
