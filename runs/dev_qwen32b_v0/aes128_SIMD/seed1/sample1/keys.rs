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
    let mut rcon = 0;

    for i in 0..NK {
        w[i * 4..(i + 1) * 4].copy_from_slice(&key[i * 4..(i + 1) * 4]);
        w[(i + 1) * 4..(i + 2) * 4].copy_from_slice(&key[i * 4..(i + 1) * 4]);
        w[(i + 2) * 4..(i + 3) * 4].copy_from_slice(&key[i * 4..(i + 1) * 4]);
        w[(i + 3) * 4..(i + 4) * 4].copy_from_slice(&key[i * 4..(i + 1) * 4]);
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        temp.copy_from_slice(&w[(i - 1) * 4..i * 4]);
        if i % NK == 0 {
            temp.rotate_right(1);
            sub(&mut [temp]);
            temp[0] ^= crate::cipher_utils::RCON[rcon];
            rcon += 1;
        } else if NK > 6 && i % NK == 4 {
            sub(&mut [temp]);
        }
        for j in 0..4 {
            w[i * 4 + j] = w[(i - NK) * 4 + j] ^ temp[j];
        }
        i += 1;
    }
}
