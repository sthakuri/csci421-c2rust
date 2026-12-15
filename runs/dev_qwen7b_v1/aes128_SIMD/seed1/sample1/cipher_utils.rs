use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    for i in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set {
            first ^= 0x1b;
        }

        second >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    let sbox: [u8; 256] = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
        // ... (rest of the sbox array)
    ];

    for i in 0..4 {
        state[i].iter_mut().zip(sbox.iter()).for_each(|(byte, &sbox_val)| {
            *byte = sbox_val;
        });
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    let rsbox: [u8; 256] = [
        0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
        // ... (rest of the rsbox array)
    ];

    for i in 0..4 {
        state[i].iter_mut().zip(rsbox.iter()).for_each(|(byte, &rsbox_val)| {
            *byte = rsbox_val;
        });
    }
}
