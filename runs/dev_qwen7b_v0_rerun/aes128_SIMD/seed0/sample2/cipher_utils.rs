use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = 0;

    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);

    for _ in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set != 0 {
            first ^= 0x1b;
        }

        second >>= 1;
        let vec_first = _mm_set1_epi8(first);
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut vec = _mm_loadu_si128(state[i].as_ptr().cast());
        let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
        vec = _mm_shuffle_epi8(sbox_vec, vec);
        _mm_storeu_si128(state[i].as_mut_ptr().cast(), vec);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut vec = _mm_loadu_si128(state[i].as_ptr().cast());
        let rsbox_vec = _mm_loadu_si128(crate::AES_RSBOX.as_ptr());
        vec = _mm_shuffle_epi8(rsbox_vec, vec);
        _mm_storeu_si128(state[i].as_mut_ptr().cast(), vec);
    }
}
