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
    for i in 0..NK * 4 {
        w[i] = key[i];
    }

    for i in NK * 4..4 * NB * (NR + 1) {
        let t = if i % NK == 0 {
            let temp = [
                g_mult(w[i - NK + 0], 0x02),
                g_mult(w[i - NK + 1], 0x03),
                g_mult(w[i - NK + 2], 0x01),
                g_mult(w[i - NK + 3], 0x01)
            ];
            let mut new_word = [
                temp[0] ^ g_mult(temp[1], 0x01),
                temp[1] ^ g_mult(temp[2], 0x02),
                temp[2] ^ g_mult(temp[3], 0x03),
                temp[3] ^ g_mult(temp[0], 0x01)
            ];
            if i % NK == 4 {
                new_word[0] ^= RCON[i / NK];
                new_word[1] ^= RCON[i / NK];
                new_word[2] ^= RCON[i / NK];
                new_word[3] ^= RCON[i / NK];
            }
            new_word
        } else {
            let temp = [
                w[i - NK + 0],
                w[i - NK + 1],
                w[i - NK + 2],
                w[i - NK + 3]
            ];
            let mut new_word = [
                temp[0] ^ temp[1] ^ temp[2] ^ temp[3],
                temp[1] ^ temp[2] ^ temp[3] ^ temp[0],
                temp[2] ^ temp[3] ^ temp[0] ^ temp[1],
                temp[3] ^ temp[0] ^ temp[1] ^ temp[2]
            ];
            if i % NK == 4 {
                new_word[0] ^= RCON[i / NK];
                new_word[1] ^= RCON[i / NK];
                new_word[2] ^= RCON[i / NK];
                new_word[3] ^= RCON[i / NK];
            }
            new_word
        };

        w[i] = t[0];
        w[i + 1] = t[1];
        w[i + 2] = t[2];
        w[i + 3] = t[3];
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut a = first as u32;
    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= a;
        }
        if a & 0x80 != 0 {
            a = (a << 1) ^ 0x1B;
        } else {
            a <<= 1;
        }
        second >>= 1;
    }
    result as u8
}
