use crate::aes::{NB};
use std::arch::x86_64::__m128i;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn byte_to_base64(byte: u8) -> u8 {
    BASE64_TABLE[byte as usize]
}

/// Encodes a buffer using Base64 encoding.
///
/// # Arguments
///
/// * `input` - A slice containing the data to be encoded.
/// * `len` - The length of the input data.
///
/// # Returns
///
/// A string containing the Base64 encoded data.
pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] : 0;
        let octet_b = i + 1 < len as usize ? input[i + 1] : 0;
        let octet_c = i + 2 < len as usize ? input[i + 2] : 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[i / 3 * 4] = byte_to_base64((triple >> 18) as u8);
        output[i / 3 * 4 + 1] = byte_to_base64((triple >> 12) as u8);
        output[i / 3 * 4 + 2] = byte_to_base64((triple >> 6) as u8);
        output[i / 3 * 4 + 3] = byte_to_base64(triple as u8);

        i += 3;
    }

    for k in (3 - (len % 3)) % 3..4 {
        output[output_len - 1 - k] = b'=';
    }

    String::from_utf8(output).unwrap()
}

/// Multiplies two 8-bit values in GF(2^8) using SSE instructions.
///
/// # Arguments
///
/// * `first` - The first value to multiply.
/// * `second` - The second value to multiply.
///
/// # Returns
///
/// The result of the multiplication.
pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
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

/// Multiplies two 128-bit values in GF(2^8) using SSE instructions.
///
/// # Arguments
///
/// * `first` - The first 128-bit value.
/// * `second` - The second 128-bit value.
///
/// # Returns
///
/// The result of the multiplication.
pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();

    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let product = _mm_xor_si128(result, _mm_and_si128(first, mask));
        result = _mm_add_epi8(product, carry);
        carry = _mm_srli_si128(carry, 1);
        second = _mm_srli_si128(second, 1);
    }

    result
}

/// Applies column operations to the state matrix using SSE instructions.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];

    for c in 0..NB {
        let a = g_mult_sse_byte(0x02, state[0][c]);
        let b = g_mult_sse_byte(0x03, state[1][c]);
        let c_val = state[2][c];
        let d = g_mult_sse_byte(0x03, state[3][c]);

        temp_state[0][c] = a ^ b ^ c_val ^ d;
        temp_state[1][c] = state[0][c] ^ a ^ b ^ c_val;
        temp_state[2][c] = state[0][c] ^ state[1][c] ^ a ^ b;
        temp_state[3][c] = g_mult_sse_byte(0x03, state[0][c]) ^ state[1][c] ^ state[2][c] ^ a;
    }

    state.copy_from_slice(&temp_state);
}
