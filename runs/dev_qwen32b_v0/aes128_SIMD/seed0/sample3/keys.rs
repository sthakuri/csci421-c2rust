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
    for i in 0..NK {
        for j in 0..NB {
            w[i * NB + j] = key[i * NB + j];
        }
    }

    let mut temp = [0u8; NB];
    let rcon = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
    let mut i = NK;
    while i < NB * (NR + 1) {
        temp.copy_from_slice(&w[(i - 1) * NB..(i - 1) * NB + NB]);
        if i % NK == 0 {
            temp.rotate_left(1);
            sub(&mut [temp]);
            temp[0] ^= rcon[i / NK];
        } else if NK > 6 && i % NK == 4 {
            sub(&mut [temp]);
        }
        for j in 0..NB {
            w[i * NB + j] = w[(i - NK) * NB + j] ^ temp[j];
        }
        i += 1;
    }
}
