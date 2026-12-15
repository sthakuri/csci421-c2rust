use crate::aes::{NB, NR};
use crate::base64::{BASE64_TABLE};
use std::arch::x86_64::*;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;

    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);
    let vec_second = _mm_set1_epi8(second);
    for i in 0..8 {
        if (_mm_movemask_epi8(_mm_and_si128(vec_second, _mm_set1_epi8(1))) & 1) == 1 {
            vec_p = _mm_xor_si128(vec_p, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = _mm_movemask_epi8(_mm_and_si128(vec_first, _mm_set1_epi8(0x80)));
        vec_first = _mm_slli_epi8(vec_first, 1);

        if hi_bit_set & 1 == 1 {
            vec_first = _mm_xor_si128(vec_first, _mm_set1_epi8(0x1B));
        }

        vec_second = _mm_srai_epi8(vec_second, 1);
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state.as_mut_ptr().add(i).cast());
        let row_bytes = unsafe { row.as_mut_ptr() };
        for j in 0..NB {
            let prefetch_addr = BASE64_TABLE.add(row_bytes[j] as usize);
            unsafe {
                _mm_prefetch(prefetch_addr.cast(), _MM_HINT_T0);
            }
            row_bytes[j] = BASE64_TABLE[row_bytes[j] as usize];
        }
        _mm_storeu_si128(state.as_mut_ptr().add(i).cast(), row);
    }
    unsafe {
        _mm_sfence();
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state.as_mut_ptr().add(i).cast());
        let row_bytes = unsafe { row.as_mut_ptr() };
        for j in 0..NB {
            let prefetch_addr = BASE64_TABLE.add(row_bytes[j] as usize);
            unsafe {
                _mm_prefetch(prefetch_addr.cast(), _MM_HINT_T0);
            }
            row_bytes[j] = BASE64_TABLE[row_bytes[j] as usize];
        }
        _mm_storeu_si128(state.as_mut_ptr().add(i).cast(), row);
    }
    unsafe {
        _mm_sfence();
    }
}
