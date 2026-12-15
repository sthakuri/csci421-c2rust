use crate::aes::{NB, NR, NK};
use std::arch::x86_64::__m128i;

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
        let mut temp = [0u8; 16];
        temp[..16].copy_from_slice(&key[i..i + 16]);
        w[i..i + 16].copy_from_slice(&temp);
        i += 16;
    }

    i = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        let prev_w = &w[(i - 16)..(i - 4)];
        let mut new_w = [0u8; 16];

        if i % (4 * NK) == 0 {
            let sbox_prev_w = sbox(prev_w);
            let mut round_const = [0u8; 4];
            round_const[0] = RCON[i / (4 * NK)];
            new_w[0..4].copy_from_slice(&round_const);
            new_w[4..8].copy_from_slice(&sbox_prev_w[4..8]);
            new_w[8..12].copy_from_slice(&sbox_prev_w[8..12]);
            new_w[12..16].copy_from_slice(&sbox_prev_w[12..16]);
        } else if NK > 6 && i % (4 * NK) == 4 {
            let sbox_prev_w = sbox(&prev_w[4..8]);
            new_w[0..4].copy_from_slice(&prev_w[0..4]);
            new_w[4..8].copy_from_slice(&sbox_prev_w);
            new_w[8..12].copy_from_slice(&prev_w[8..12]);
            new_w[12..16].copy_from_slice(&prev_w[12..16]);
        } else {
            new_w.copy_from_slice(prev_w);
        }

        for j in 0..16 {
            w[i + j] = new_w[j];
        }

        i += 16;
    }
}

fn sbox(data: &[u8; 16]) -> [u8; 16] {
    let sbox = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
        // ... rest of the sbox data ...
    ];

    let mut result = [0u8; 16];
    for j in 0..16 {
        result[j] = sbox[data[j] as usize];
    }
    result
}

const RCON: &[u8] = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
