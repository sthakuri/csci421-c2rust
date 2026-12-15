use crate::aes::{NB};
use std::arch::x86_64::__m128i;
use std::mem::MaybeUninit;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];
    let mut j = 0;
    for i in (0..len).step_by(3) {
        let octet_a = i + 1 < len then input[i] else 0;
        let octet_b = i + 2 < len then input[i + 1] else 0;
        let octet_c = i + 3 < len then input[i + 2] else 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        output[j + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[j + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[j + 3] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 4;
    }

    for k in (0..(3 - (len % 3)) % 3).rev() {
        output[j - 1 - k] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut multiplier = second as u16;
    for _ in 0..8 {
        if (multiplier & 1) != 0 {
            result ^= first as u16;
        }
        if result & 0x80 != 0 {
            carry = 0x1b;
        } else {
            carry = 0;
        }
        result = (result << 1) | carry;
        multiplier >>= 1;
    }
    result as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();
    let mut multiplier = _mm_and_si128(second, _mm_set1_epi8(0x01));
    for _ in 0..8 {
        let mask = _mm_cmpeq_epi8(multiplier, _mm_setzero_si128());
        result = _mm_or_si128(result, _mm_and_si128(first, mask));
        carry = _mm_and_si128(_mm_cmpgt_epi8(first, _mm_setzero_si128()), mask);
        result = _mm_xor_si128(result, _mm_srli_si128(carry, 7));
        multiplier = _mm_srli_si128(multiplier, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    unsafe {
        let ptr = state.as_mut_ptr() as *mut __m128i;
        let ptr_temp = temp_state.as_mut_ptr() as *mut __m128i;
        for c in 0..NB {
            let col = _mm_setzero_si128();
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_set1_epi8(g_mult_sse_byte((*row)[c], 0x02));
                col = _mm_xor_si128(col, element);
            }
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_set1_epi8(g_mult_sse_byte((*row)[c], 0x03));
                col = _mm_xor_si128(col, element);
            }
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_loadu_si128(ptr.add(r + 8));
                col = _mm_xor_si128(col, element);
            }
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_loadu_si128(ptr.add(r + 16));
                col = _mm_xor_si128(col, element);
            }
            _mm_storeu_si128(ptr_temp.add(c), col);
        }
        state.copy_from_slice(&temp_state);
    }
}
