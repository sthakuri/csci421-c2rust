use crate::aes::{NB};
use std::str::FromStr;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut output = String::with_capacity(4 * ((len + 2) / 3));

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = ((octet_a as u32) << 16) | ((octet_b as u32) << 8) | (octet_c as u32);

        output.push(BASE64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize] as char);
    }

    if (len % 3) == 1 {
        output.pop();
        output.pop();
        output.push('=');
    } else if (len % 3) == 2 {
        output.pop();
        output.push('=');
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut product = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            product ^= first.rotate_left(i);
        }
        carry <<= 1;
        if first & 0x80 == 0x80 {
            carry |= 0x01;
        }
        first <<= 1;
    }
    if carry & 0x1B == 0x1B {
        product ^= 0x1B;
    }
    product
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..8 {
        if _mm_movemask_epi8(second) & (1 << i) != 0 {
            result = _mm_xor_si128(result, _mm_slli_si128(first, i));
        }
        first = _mm_slli_si128(first, 1);
        if _mm_movemask_epi8(first) & 0x80 != 0 {
            result = _mm_xor_si128(result, _mm_set1_epi8(0x1B));
        }
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut col = [_mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128()];
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c]);
            col[0] = _mm_xor_si128(col[0], _mm_mullo_epi8(value, _mm_set1_epi8(2)));
            col[1] = _mm_xor_si128(col[1], _mm_mullo_epi8(value, _mm_set1_epi8(3)));
            col[2] = _mm_xor_si128(col[2], value);
            col[3] = _mm_xor_si128(col[3], _mm_mullo_epi8(value, _mm_set1_epi8(2)));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(col[r % 4], 0) as u8;
        }
    }
}
