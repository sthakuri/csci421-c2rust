use crate::aes::{NB};
use std::arch::x86_64::__m128i;
use std::ffi::CString;
use std::os::raw::c_char;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_block(triple: u32) -> [u8; 4] {
    [
        BASE64_TABLE[(triple >> 18) as usize],
        BASE64_TABLE[(triple >> 12) as usize],
        BASE64_TABLE[(triple >> 6) as usize],
        BASE64_TABLE[triple as usize],
    ]
}

fn encode_trailing_octets(octet_a: u8, octet_b: Option<u8>) -> [u8; 4] {
    match octet_b {
        Some(octet_b) => {
            let triple = ((octet_a as u32) << 16) | ((octet_b as u32) << 8);
            encode_block(triple)
        }
        None => {
            let triple = ((octet_a as u32) << 16);
            encode_block(triple).into_iter().take(2).chain([b'=', b'=']).collect::<Vec<_>>()[..4]
                .try_into()
                .unwrap()
        }
    }
}

impl From<u8> for char {
    fn from(byte: u8) -> Self {
        unsafe { *BASE64_TABLE.get_unchecked(byte as usize) as char }
    }
}

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let mut output = String::with_capacity((4 * (len + 2) / 3) + 1);
    let mut i = 0;

    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { Some(input[i]) } else { None };
        i += 1;
        let octet_c = if i < len { Some(input[i]) } else { None };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b.map_or(0, |b| b as u32) << 8) | (octet_c.map_or(0, |c| c as u32));

        output.push(char::from(BASE64_TABLE[(triple >> 18) as usize]));
        output.push(char::from(BASE64_TABLE[(triple >> 12) as usize]));
        output.push(char::from(BASE64_TABLE[(triple >> 6) as usize]));
        output.push(char::from(BASE64_TABLE[triple as usize]));
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output.push('=');
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut mask = 0x01;

    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= first ^ carry;
        }

        carry = if first & 0x80 != 0 { 0x1b } else { 0 };

        first <<= 1;
        second >>= 1;
    }

    result
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();

    for _ in 0..8 {
        let current_bit = _mm_and_si128(second, _mm_set1_epi8(1));
        let temp = _mm_xor_si128(result, _mm_and_si128(first, current_bit));
        result = temp;
        carry = _mm_add_epi8(carry, _mm_and_si128(_mm_slli_epi16(first, 8), current_bit));

        first = _mm_slli_epi16(first, 1);
        second = _mm_srli_epi16(second, 1);
    }

    result = _mm_add_epi8(result, carry);
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut col0 = _mm_setzero_si128();
    let mut col1 = _mm_setzero_si128();
    let mut col2 = _mm_setzero_si128();
    let mut col3 = _mm_setzero_si128();

    for i in 0..4 {
        col0 = _mm_xor_si128(col0, _mm_slli_epi16(_mm_set1_epi8(state[i][0]), (3 - i) * 8));
        col1 = _mm_xor_si128(col1, _mm_slli_epi16(_mm_set1_epi8(state[i][1]), (3 - i) * 8));
        col2 = _mm_xor_si128(col2, _mm_slli_epi16(_mm_set1_epi8(state[i][2]), (3 - i) * 8));
        col3 = _mm_xor_si128(col3, _mm_slli_epi16(_mm_set1_epi8(state[i][3]), (3 - i) * 8));
    }

    state[0].iter_mut().zip(col0.iter()).for_each(|(out, val)| *out = *val as u8);
    state[1].iter_mut().zip(col1.iter()).for_each(|(out, val)| *out = *val as u8);
    state[2].iter_mut().zip(col2.iter()).for_each(|(out, val)| *out = *val as u8);
    state[3].iter_mut().zip(col3.iter()).for_each(|(out, val)| *out = *val as u8);
}
