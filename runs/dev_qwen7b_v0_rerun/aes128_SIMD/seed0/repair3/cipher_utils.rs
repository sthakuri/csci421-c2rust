use crate::aes::{NB, NR};
use crate::base64::g_mult_sse;
use std::arch::x86_64::*;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let first_vec = _mm_set1_epi8(first);
    let second_vec = _mm_set1_epi8(second);
    let result_vec = g_mult_sse(first_vec, second_vec);
    unsafe { _mm_cvtsi128_si32(result_vec) } as u8
}

fn sub(state: &mut [[u8; NB]; 4]) {
    let sbox: [u8; 256] = [
        // ... (same as in the C code)
    ];

    for row in 0..4 {
        let row_ptr = state[row].as_mut_ptr();
        unsafe {
            _mm_storeu_si128(row_ptr as *mut __m128i, g_mult_sse(_mm_loadu_si128(row_ptr as *const __m128i), _mm_set1_epi8(sbox[*row_ptr as usize])));
        }
    }
}

fn inv_sub(state: &mut [[u8; NB]; 4]) {
    let rsbox: [u8; 256] = [
        // ... (same as in the C code)
    ];

    for row in 0..4 {
        let row_ptr = state[row].as_mut_ptr();
        unsafe {
            _mm_storeu_si128(row_ptr as *mut __m128i, g_mult_sse(_mm_loadu_si128(row_ptr as *const __m128i), _mm_set1_epi8(rsbox[*row_ptr as usize])));
        }
    }
}
