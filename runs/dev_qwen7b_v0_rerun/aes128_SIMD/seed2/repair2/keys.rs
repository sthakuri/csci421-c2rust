use crate::aes::{NB, NR, NK};

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut i = 0;
    while i < 4 * NK {
        w[i..i + 16].copy_from_slice(&key[i..i + 16]);
        i += 16;
    }

    i = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        let prev_w = &w[(i - 16)..(i - 4)];
        let mut new_w = [0u8; 16];

        if i % (4 * NK) == 0 {
            let mut round_const = [0u8; 4];
            round_const[0] = RCON[i / (4 * NK)];
            new_w[0..4].copy_from_slice(&round_const);
            new_w[4..8].copy_from_slice(&prev_w[4..8]);
            new_w[8..12].copy_from_slice(&prev_w[8..12]);
            new_w[12..16].copy_from_slice(&prev_w[12..16]);
        } else if NK > 6 && i % (4 * NK) == 4 {
            new_w[0..4].copy_from_slice(prev_w);
            new_w[4..8].copy_from_slice(&sbox(&prev_w[4..8]));
            new_w[8..12].copy_from_slice(prev_w[8..12]);
            new_w[12..16].copy_from_slice(prev_w[12..16]);
        } else {
            new_w.copy_from_slice(prev_w);
        }

        for j in 0..16 {
            w[i + j] = new_w[j];
        }

        i += 16;
    }
}

const RCON: &[u8] = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
