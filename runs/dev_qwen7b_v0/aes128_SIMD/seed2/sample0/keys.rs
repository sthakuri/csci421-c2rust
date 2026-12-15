use crate::aes::{NB, NR, NK};
use std::slice::from_raw_parts_mut;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut w_index = 0;
    for i in 0..NK * 4 {
        w[w_index] = key[i];
        w_index += 1;
    }

    while w_index < NR * 4 * NB {
        let temp = w[w_index - 4];
        if w_index % (NK * 4) == 0 {
            let mut t = _mm_loadu_si128(&temp.to_le_bytes()[0..16] as *const __m128i);
            t = _mm_shuffle_epi32(t, _MM_SHUFFLE(3, 0, 1, 2));
            t = _mm_xor_si128(t, _mm_set1_epi8(crate::aes::RCON[w_index / (NK * 4)]));
            let mut sbox_result = [0u8; 4];
            for j in 0..4 {
                let sbox_val = unsafe { core::ptr::addr_of!(crate::aes::SBOX)[t.extract(j) as usize] };
                sbox_result[j] = sbox_val;
            }
            t = _mm_loadu_si128(sbox_result.as_ptr() as *const __m128i);
            t = _mm_xor_si128(t, _mm_loadu_si128(&w[w_index - NK * 4].to_le_bytes()[0..16] as *const __m128i));
            w[w_index] = u32::from_le_bytes([t.extract(0), t.extract(1), t.extract(2), t.extract(3)] as [u8; 4]);
        } else if NK > 6 && w_index % (NK * 4) == 4 {
            let mut t = _mm_loadu_si128(&temp.to_le_bytes()[0..16] as *const __m128i);
            let mut sbox_result = [0u8; 16];
            for j in 0..16 {
                let sbox_val = unsafe { core::ptr::addr_of!(crate::aes::SBOX)[t.extract(j) as usize] };
                sbox_result[j] = sbox_val;
            }
            t = _mm_loadu_si128(sbox_result.as_ptr() as *const __m128i);
            t = _mm_xor_si128(t, _mm_loadu_si128(&w[w_index - NK * 4].to_le_bytes()[0..16] as *const __m128i));
            w[w_index] = u32::from_le_bytes([t.extract(0), t.extract(1), t.extract(2), t.extract(3)] as [u8; 4]);
        } else {
            w[w_index] = w[w_index - 4] ^ w[w_index - NK * 4];
        }
        w_index += 1;
    }
}
