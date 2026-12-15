use crate::aes::{NB, NR, NK};
use crate::cipher_utils::g_mult_sse;
use std::arch::x86_64::*;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let rcon: [u8; 11] = [
        // ... (same as in the C code)
    ];

    for i in 0..NK {
        w[i * 4] = key[i * 4];
        w[i * 4 + 1] = key[i * 4 + 1];
        w[i * 4 + 2] = key[i * 4 + 2];
        w[i * 4 + 3] = key[i * 4 + 3];
    }

    for i in NK..4 * (NR + 1) {
        let temp = w[(i - 1) * 4];
        let mut new_word = [0u8; 4];

        if i % NK == 0 {
            let temp_vec = _mm_loadu_si128(temp as *const __m128i);
            let shuffled = _mm_shuffle_epi32(temp_vec, _MM_SHUFFLE(3, 0, 1, 2));
            let sboxed = g_mult_sse(shuffled, _mm_set1_epi8(rcon[i / NK]));
            let sboxed_vec = _mm_loadu_si128(sboxed.as_ptr() as *const __m128i);
            new_word.copy_from_slice(&unsafe { _mm_loadu_si128(sboxed_vec.as_ptr() as *const [u8; 16])[..4] });
        } else if NK > 6 && (i % NK == 4) {
            let temp_vec = _mm_loadu_si128(temp as *const __m128i);
            let sboxed = g_mult_sse(temp_vec, temp_vec);
            let sboxed_vec = _mm_loadu_si128(sboxed.as_ptr() as *const __m128i);
            new_word.copy_from_slice(&unsafe { _mm_loadu_si128(sboxed_vec.as_ptr() as *const [u8; 16])[..4] });
        }

        let prev_w = w[(i - NK) * 4];
        let prev_w_vec = _mm_loadu_si128(prev_w as *const __m128i);
        let new_word_vec = _mm_xor_si128(prev_w_vec, _mm_loadu_si128(new_word.as_ptr() as *const __m128i));
        _mm_storeu_si128((w as *mut u8).add(i * 4) as *mut __m128i, new_word_vec);
    }
}
