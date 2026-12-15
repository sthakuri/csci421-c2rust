use crate::aes::{NB, NR, NK};
use crate::cipher_utils::g_mult;
use crate::aes::{sbox, RCON};

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut temp = [0u8; 4];
    let mut rcon_index = 0;

    for i in 0..NK {
        w[i * 4..(i + 1) * 4].copy_from_slice(&key[i * 4..(i + 1) * 4]);
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        temp.copy_from_slice(&w[(i - 1) * 4..i * 4]);

        if i % NK == 0 {
            temp.rotate_left(1);
            for j in 0..4 {
                temp[j] = sbox[temp[j] as usize];
            }
            temp[0] ^= RCON[rcon_index];
            rcon_index += 1;
        } else if NK > 6 && i % NK == 4 {
            for j in 0..4 {
                temp[j] = sbox[temp[j] as usize];
            }
        }

        for j in 0..4 {
            w[i * 4 + j] = w[(i - NK) * 4 + j] ^ temp[j];
        }

        i += 1;
    }
}

const RCON: [u8; 11] = [
    0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36
];

pub const fn rcon(byte: usize) -> u8 {
    RCON[byte]
}
