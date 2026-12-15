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
    let rcon: [u8; 11] = [
        // ... (copy the Rcon array from aes.h here)
    ];

    let mut i = 0;
    while i < 4 * NK {
        w[i] = key[i];
        w[i + 1] = key[i + 1];
        w[i + 2] = key[i + 2];
        w[i + 3] = key[i + 3];
        i += 4;
    }

    i = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        let temp = w[i - 4];
        let mut new_word = g_mult_sse(
            _mm_set1_epi8(rcon[i / 32]),
            _mm_set1_epi8(temp),
        );

        if i % 4 == 0 {
            let word = _mm_loadu_si128((__m128i*) &key[i - 4 * NK]);
            new_word = _mm_xor_si128(new_word, word);
            let rotated_word = _mm_shuffle_epi32(word, _MM_SHUFFLE(3, 0, 1, 2));
            let sboxed_rotated_word = _mm_set1_epi8(rsbox[_mm_extract_epi8(rotated_word, 0) as usize]);
            new_word = _mm_xor_si128(new_word, sboxed_rotated_word);
        } else if NK > 6 && i % 4 == 4 {
            let word = _mm_loadu_si128((__m128i*) &key[i - 4 * NK]);
            new_word = _mm_xor_si128(new_word, word);
            let sboxed_word = _mm_set1_epi8(rsbox[_mm_extract_epi8(word, 0) as usize]);
            new_word = _mm_xor_si128(new_word, sboxed_word);
            let sboxed_word2 = _mm_set1_epi8(rsbox[_mm_extract_epi8(word, 1) as usize]);
            new_word = _mm_xor_si128(new_word, sboxed_word2);
            let sboxed_word3 = _mm_set1_epi8(rsbox[_mm_extract_epi8(word, 2) as usize]);
            new_word = _mm_xor_si128(new_word, sboxed_word3);
        }

        w[i] = _mm_extract_epi8(new_word, 0) as u8;
        w[i + 1] = _mm_extract_epi8(new_word, 1) as u8;
        w[i + 2] = _mm_extract_epi8(new_word, 2) as u8;
        w[i + 3] = _mm_extract_epi8(new_word, 3) as u8;
        i += 4;
    }
}
