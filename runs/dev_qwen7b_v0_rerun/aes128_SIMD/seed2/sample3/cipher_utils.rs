use crate::aes::{NB, NR};
use array_init::array_init;

const SBOX: [u8; 256] = [
    // ... (same as in C code)
];
const RSBOX: [u8; 256] = [
    // ... (same as in C code)
];
const RCON: [u8; 11] = [0, 1, 2, 4, 8, 16, 32, 64, 128, 27, 54];

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = false;
    for i in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }
        hi_bit_set = first & 0x80 != 0;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1b;
        }
        second >>= 1;
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128((__m128i*) &state[i][0]);
        let row_bytes = unsafe { &mut *(row.as_mut_ptr() as *mut [u8; 16]) };
        for j in 0..NB {
            row_bytes[j] = SBOX[row_bytes[j]];
        }
        _mm_storeu_si128((__m128i*) &state[i][0], row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128((__m128i*) &state[i][0]);
        let row_bytes = unsafe { &mut *(row.as_mut_ptr() as *mut [u8; 16]) };
        for j in 0..NB {
            row_bytes[j] = RSBOX[row_bytes[j]];
        }
        _mm_storeu_si128((__m128i*) &state[i][0], row);
    }
}
