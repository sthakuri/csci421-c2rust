use crate::aes::{NB, NR, NK};
use std::arch::x86_64::__m128i;

const SBOX: &[u8; 256] = &[
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... (rest of the sbox values)
];

const RCON: &[u8; 11] = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut i = 0;
    let mut temp = _mm_setzero_si128();
    let mut temp_bytes = [0; 16];
    while i < 4 * NK {
        temp = _mm_loadu_si128(&key[i..i + 16].as_ptr().cast::<__m128i>());
        _mm_storeu_si128(&w[i..i + 16].as_ptr().cast::<__m128i>(), temp);
        i += 16;
    }

    i = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        temp = _mm_loadu_si128(&w[4 * (i - 4)].as_ptr().cast::<__m128i>());
        if i % (4 * NK) == 0 {
            temp = _mm_shuffle_epi32(temp, _MM_SHUFFLE(3, 0, 1, 2));
            _mm_storeu_si128(&temp_bytes.as_ptr().cast::<__m128i>(), temp);
            for j in 0..4 {
                temp_bytes[j] = SBOX[temp_bytes[j]];
            }
            temp_bytes[0] ^= RCON[i / (4 * NK)];
            temp = _mm_loadu_si128(&temp_bytes.as_ptr().cast::<__m128i>());
        } else if NK > 6 && (i % (4 * NK) == 4) {
            _mm_storeu_si128(&temp_bytes.as_ptr().cast::<__m128i>(), temp);
            for j in 0..4 {
                temp_bytes[j] = SBOX[temp_bytes[j]];
                temp_bytes[j + 1] = SBOX[temp_bytes[j + 1]];
                temp_bytes[j + 2] = SBOX[temp_bytes[j + 2]];
                temp_bytes[j + 3] = SBOX[temp_bytes[j + 3]];
            }
            temp = _mm_loadu_si128(&temp_bytes.as_ptr().cast::<__m128i>());
        }

        let w_i_Nk = _mm_loadu_si128(&w[4 * (i - 4 * NK)].as_ptr().cast::<__m128i>());
        temp = _mm_xor_si128(temp, w_i_Nk);
        _mm_storeu_si128(&w[4 * i].as_ptr().cast::<__m128i>(), temp);

        i += 4;
    }
}
