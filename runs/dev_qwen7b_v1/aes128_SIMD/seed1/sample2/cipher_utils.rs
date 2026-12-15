use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

/// Multiplies two 8-bit values in GF(2^8).
///
/// # Arguments
///
/// * `first` - The first value to multiply.
/// * `second` - The second value to multiply.
///
/// # Returns
///
/// The result of the multiplication.
pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = false;

    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= first;
            if carry {
                result ^= 0x1b;
            }
        }
        carry = first & 0x80 != 0;
        first <<= 1;
        if carry {
            first ^= 0x1b;
        }
        second >>= 1;
    }

    result
}

/// Substitutes the bytes of the state matrix using the S-box.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row_ptr = state[i].as_mut_ptr();
        unsafe {
            let row = _mm_loadu_si128(row_ptr.cast());
            let sboxed_row = _mm_shuffle_epi8(sbox(), row);
            _mm_storeu_si128(row_ptr.cast(), sboxed_row);
        }
    }
}

/// Inverts the substitution of the bytes of the state matrix using the inverse S-box.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row_ptr = state[i].as_mut_ptr();
        unsafe {
            let row = _mm_loadu_si128(row_ptr.cast());
            let inv_sboxed_row = _mm_shuffle_epi8(rsbox(), row);
            _mm_storeu_si128(row_ptr.cast(), inv_sboxed_row);
        }
    }
}
