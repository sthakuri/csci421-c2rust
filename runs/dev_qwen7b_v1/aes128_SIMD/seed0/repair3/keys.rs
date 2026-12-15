use crate::aes::{NB, NR, NK};
use crate::cipher_utils::{g_mult, sub, inv_sub};
use crate::matrix::{columns, inv_columns};
use std::arch::x86_64::*;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut i: usize = 0;
    while i < 4 * NK {
        w[i] = key[i];
        w[i + 1] = key[i + 1];
        w[i + 2] = key[i + 2];
        w[i + 3] = key[i + 3];
        i += 4;
    }

    while i < 4 * NB * (NR + 1) {
        let mut temp = _mm_loadu_si128(w.as_ptr().add(i - 4).cast());
        if i % (4 * NK) == 0 {
            temp = _mm_shuffle_epi32(temp, _MM_SHUFFLE(3, 0, 1, 2));
            sub(&mut temp);
            w[i - 4] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0xE), _mm_extract_epi8(temp, 0));
            w[i - 3] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0xB), _mm_extract_epi8(temp, 1));
            w[i - 2] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0xD), _mm_extract_epi8(temp, 2));
            w[i - 1] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0x9), _mm_extract_epi8(temp, 3));
        } else if NK > 6 && (i % (4 * NK) == 4) {
            sub(&mut temp);
            columns(&mut temp);
        }

        temp = _mm_add_epi32(temp, _mm_loadu_si128(w.as_ptr().add(i - 4 * NK).cast()));
        _mm_storeu_si128(w.as_mut_ptr().add(i).cast(), temp);
        i += 4;
    }
}

pub fn inv_expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut i: usize = 0;
    while i < 4 * NK {
        w[i] = key[i];
        w[i + 1] = key[i + 1];
        w[i + 2] = key[i + 2];
        w[i + 3] = key[i + 3];
        i += 4;
    }

    while i < 4 * NB * (NR + 1) {
        let mut temp = _mm_loadu_si128(w.as_ptr().add(i - 4).cast());
        if i % (4 * NK) == 0 {
            temp = _mm_shuffle_epi32(temp, _MM_SHUFFLE(3, 0, 1, 2));
            inv_sub(&mut temp);
            w[i - 4] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0x9), _mm_extract_epi8(temp, 0));
            w[i - 3] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0xD), _mm_extract_epi8(temp, 1));
            w[i - 2] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0xB), _mm_extract_epi8(temp, 2));
            w[i - 1] ^= g_mult(g_mult(RCON[i / (4 * NK)], 0xE), _mm_extract_epi8(temp, 3));
        } else if NK > 6 && (i % (4 * NK) == 4) {
            inv_sub(&mut temp);
            inv_columns(&mut temp);
        }

        temp = _mm_add_epi32(temp, _mm_loadu_si128(w.as_ptr().add(i - 4 * NK).cast()));
        _mm_storeu_si128(w.as_mut_ptr().add(i).cast(), temp);
        i += 4;
    }
}
