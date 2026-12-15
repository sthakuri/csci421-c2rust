use crate::aes::{NB, NR, NK};
use std::arch::x86_64::*;
use std::mem::MaybeUninit;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for r in 0..4 {
        for c in 0..NB {
            state[r][c] ^= round_key[r][c];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut words = [0u32; 4 * (NK + 1)];
    for i in 0..NK {
        words[i] = u32::from_le_bytes([
            key[i * 4],
            key[i * 4 + 1],
            key[i * 4 + 2],
            key[i * 4 + 3],
        ]);
    }

    for i in NK..4 * (NK + 1) {
        let temp = words[i - 1];
        if i % NK == 0 {
            let t = temp.rotate_right(8) ^ temp.rotate_right(16) ^ temp.rotate_right(24) ^ u32::from_le_bytes([0x01, 0x02, 0x04, 0x08])[i / NK - 1];
            words[i] = (g_mult(t, 0x02) ^ g_mult(g_mult(t, 0x03), 0x05) ^ t) ^ words[i - NK];
        } else if NK > 6 && i % NK == 4 {
            words[i] = g_mult(g_mult(g_mult(g_mult(words[i - 1], 0x02), 0x02), 0x02), 0x03) ^ words[i - NK];
        } else {
            words[i] = words[i - 1] ^ words[i - NK];
        }
    }

    for i in 0..4 * (NR + 1) {
        let word = words[i];
        w[i * 4] = (word & 0xFF) as u8;
        w[i * 4 + 1] = ((word >> 8) & 0xFF) as u8;
        w[i * 4 + 2] = ((word >> 16) & 0xFF) as u8;
        w[i * 4 + 3] = ((word >> 24) & 0xFF) as u8;
    }
}
