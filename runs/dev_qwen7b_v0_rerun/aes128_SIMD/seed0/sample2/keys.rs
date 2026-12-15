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
        w[i] = key[i];
        w[i + 1] = key[i + 1];
        w[i + 2] = key[i + 2];
        w[i + 3] = key[i + 3];
        i += 4;
    }

    let mut t = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        if t % (4 * NK) == 0 {
            let temp = w[t - 4];
            let temp_vec = _mm_loadu_si128(&[temp, temp, temp, temp]);
            let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
            let rotated_vec = _mm_shuffle_epi32(temp_vec, _MM_SHUFFLE(3, 0, 1, 2));
            let sboxed_vec = _mm_shuffle_epi8(sbox_vec, rotated_vec);
            w[t] = _mm_extract_epi8(sboxed_vec, 0) ^ crate::AES_RCON[t / (4 * NB)];
            w[t + 1] = _mm_extract_epi8(sboxed_vec, 1) ^ crate::AES_RCON[t / (4 * NB)];
            w[t + 2] = _mm_extract_epi8(sboxed_vec, 2) ^ crate::AES_RCON[t / (4 * NB)];
            w[t + 3] = _mm_extract_epi8(sboxed_vec, 3) ^ crate::AES_RCON[t / (4 * NB)];
        } else if t % 4 == 0 {
            let temp = w[t - 4];
            let temp_vec = _mm_loadu_si128(&[temp, temp, temp, temp]);
            let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
            let sboxed_vec = _mm_shuffle_epi8(sbox_vec, temp_vec);
            w[t] = _mm_extract_epi8(sboxed_vec, 0);
            w[t + 1] = _mm_extract_epi8(sboxed_vec, 1);
            w[t + 2] = _mm_extract_epi8(sboxed_vec, 2);
            w[t + 3] = _mm_extract_epi8(sboxed_vec, 3);
        } else {
            let temp = w[t - 4];
            let temp_vec = _mm_loadu_si128(&[temp, temp, temp, temp]);
            let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
            let sboxed_vec = _mm_shuffle_epi8(sbox_vec, temp_vec);
            w[t] = _mm_extract_epi8(sboxed_vec, 0);
            w[t + 1] = _mm_extract_epi8(sboxed_vec, 1);
            w[t + 2] = _mm_extract_epi8(sboxed_vec, 2);
            w[t + 3] = _mm_extract_epi8(sboxed_vec, 3);
        }
        t += 4;
    }
}
