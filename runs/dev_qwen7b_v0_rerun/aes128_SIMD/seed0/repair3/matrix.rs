use crate::aes::{NB, NR};
use crate::cipher_utils::g_mult_sse;
use std::arch::x86_64::*;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let sbox: [u8; 256] = [
        // ... (same as in the C code)
    ];

    for col in 0..NB {
        let temp0 = _mm_setzero_si128();
        let temp1 = _mm_setzero_si128();
        let temp2 = _mm_setzero_si128();
        let temp3 = _mm_setzero_si128();

        for row in 0..4 {
            let row_bytes = state[row][col];
            let sboxed_value = _mm_set1_epi8(sbox[row_bytes as usize]);
            match row {
                0 => temp0 = _mm_xor_si128(temp0, sboxed_value),
                1 => temp1 = _mm_xor_si128(temp1, sboxed_value),
                2 => temp2 = _mm_xor_si128(temp2, sboxed_value),
                3 => temp3 = _mm_xor_si128(temp3, sboxed_value),
                _ => {}
            }
        }

        state[0][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp0, _mm_set1_epi8(0x02))) } as u8;
        state[1][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp1, _mm_set1_epi8(0x02))) } as u8;
        state[2][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp2, _mm_set1_epi8(0x02))) } as u8;
        state[3][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp3, _mm_set1_epi8(0x02))) } as u8;
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let rsbox: [u8; 256] = [
        // ... (same as in the C code)
    ];

    for col in 0..NB {
        let temp0 = _mm_setzero_si128();
        let temp1 = _mm_setzero_si128();
        let temp2 = _mm_setzero_si128();
        let temp3 = _mm_setzero_si128();

        for row in 0..4 {
            let row_bytes = state[row][col];
            let rsboxed_value = _mm_set1_epi8(rsbox[row_bytes as usize]);
            match row {
                0 => temp0 = _mm_xor_si128(temp0, rsboxed_value),
                1 => temp1 = _mm_xor_si128(temp1, rsboxed_value),
                2 => temp2 = _mm_xor_si128(temp2, rsboxed_value),
                3 => temp3 = _mm_xor_si128(temp3, rsboxed_value),
                _ => {}
            }
        }

        state[0][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp0, _mm_set1_epi8(0x0e))) } as u8;
        state[1][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp1, _mm_set1_epi8(0x0e))) } as u8;
        state[2][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp2, _mm_set1_epi8(0x0e))) } as u8;
        state[3][col] = unsafe { _mm_cvtsi128_si32(g_mult_sse(temp3, _mm_set1_epi8(0x0e))) } as u8;
    }
}
