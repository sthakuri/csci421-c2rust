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
    let mut temp = [0u8; 16];
    for i in 0..NK * 4 {
        temp.copy_from_slice(&key[i..i + 16]);
        w[i * 4..(i + 1) * 4].copy_from_slice(&temp);
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        let prev_w = &w[(i - 1) * 4..(i) * 4];
        if i % NK == 0 {
            let rotated = _mm_loadu_si128(prev_w.as_ptr() as *const __m128i);
            let shuffled = _mm_shuffle_epi32(rotated, _MM_SHUFFLE(3, 0, 1, 2));
            let sboxed = _mm_setzero_si128();
            for j in 0..4 {
                let sbox_value = g_mult_sse_byte(shuffled.extract::<u8>(j), 0x01);
                sboxed.insert(j as usize, sbox_value);
            }
            let rcon_value = RCON[i / NK];
            let rcon_vec = _mm_set1_epi8(rcon_value);
            let w_i = _mm_add_epi8(sboxed, rcon_vec);
            _mm_storeu_si128(w.as_mut_ptr().add(i * 4) as *mut __m128i, w_i);
        } else if NK > 6 && (i % NK == 4) {
            let prev_w = &w[(i - 4) * 4..(i) * 4];
            let sboxed = _mm_setzero_si128();
            for j in 0..4 {
                let sbox_value = g_mult_sse_byte(prev_w.extract::<u8>(j), 0x01);
                sboxed.insert(j as usize, sbox_value);
            }
            let w_i = _mm_add_epi8(sboxed, sboxed);
            _mm_storeu_si128(w.as_mut_ptr().add(i * 4) as *mut __m128i, w_i);
        }

        let prev_w = &w[(i - Nk) * 4..(i - Nk + 1) * 4];
        let current_w = &w[(i) * 4..(i + 1) * 4];
        let w_i = _mm_add_epi8(current_w, prev_w);
        _mm_storeu_si128(w.as_mut_ptr().add(i * 4) as *mut __m128i, w_i);

        i += 1;
    }
}
