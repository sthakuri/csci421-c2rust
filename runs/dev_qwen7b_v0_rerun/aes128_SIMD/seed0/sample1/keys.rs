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
    for i in 0..NK {
        for j in 0..NB {
            w[i * NB + j] = key[i * NB + j];
        }
    }

    let rcon = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

    for i in NK..NB * (NR + 1) {
        let temp = [w[(i - 1) * NB + 0], w[(i - 1) * NB + 1], w[(i - 1) * NB + 2], w[(i - 1) * NB + 3]];

        if i % NK == 0 {
            let mut rotated = [temp[1], temp[2], temp[3], temp[0]];
            for j in 0..4 {
                rotated[j] = g_mult(rotated[j], rcon[i / NK]);
            }
            let mut substituted = [0; 4];
            for j in 0..4 {
                substituted[j] = BASE64_TABLE[rotated[j] as usize];
            }
            w[i * NB + 0] = substituted[0];
            w[i * NB + 1] = substituted[1];
            w[i * NB + 2] = substituted[2];
            w[i * NB + 3] = substituted[3];
        } else if NK > 6 && i % NK == 4 {
            let mut substituted = [0; 4];
            for j in 0..4 {
                substituted[j] = BASE64_TABLE[temp[j] as usize];
            }
            w[i * NB + 0] = substituted[0];
            w[i * NB + 1] = substituted[1];
            w[i * NB + 2] = substituted[2];
            w[i * NB + 3] = substituted[3];
        }

        let w_i_Nk = [w[(i - NK) * NB + 0], w[(i - NK) * NB + 1], w[(i - NK) * NB + 2], w[(i - NK) * NB + 3]];
        let temp_vec = _mm_loadu_si128(&temp[0] as *const u8 as *const __m128i);
        let w_i_Nk_vec = _mm_loadu_si128(&w_i_Nk[0] as *const u8 as *const __m128i);
        let xored_vec = _mm_xor_si128(temp_vec, w_i_Nk_vec);
        _mm_storeu_si128(&w[i * NB] as *mut u8 as *mut __m128i, xored_vec);
    }
}
