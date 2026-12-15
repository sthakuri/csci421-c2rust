use crate::aes::{NB, NR};
use std::slice::from_raw_parts;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut product = 0;
    let mut multiplier = second as u16;
    for _ in 0..8 {
        if (multiplier & 1) != 0 {
            product ^= first as u16;
        }
        if product & 0x80 != 0 {
            product = (product << 1) ^ 0x1B;
        } else {
            product = product << 1;
        }
        multiplier >>= 1;
    }
    product as u8
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = from_raw_parts(state[i].as_ptr(), NB);
        let mut row_vec = _mm_loadu_si128(row.as_ptr() as *const __m128i);
        for j in 0..NB {
            let sbox_val = unsafe { core::ptr::addr_of!(crate::aes::SBOX)[row_vec.extract(j) as usize] };
            row_vec.replace(j, sbox_val);
        }
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row_vec);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = from_raw_parts(state[i].as_ptr(), NB);
        let mut row_vec = _mm_loadu_si128(row.as_ptr() as *const __m128i);
        for j in 0..NB {
            let rsbox_val = unsafe { core::ptr::addr_of!(crate::aes::RSBOX)[row_vec.extract(j) as usize] };
            row_vec.replace(j, rsbox_val);
        }
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row_vec);
    }
}
