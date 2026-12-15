use crate::aes::{NB};
use std::arch::x86_64::__m128i;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_block(triple: u32) -> [u8; 4] {
    [
        BASE64_TABLE[(triple >> 18) as usize & 0x3F],
        BASE64_TABLE[(triple >> 12) as usize & 0x3F],
        BASE64_TABLE[(triple >> 6) as usize & 0x3F],
        BASE64_TABLE[(triple & 0x3F) as usize],
    ]
}

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len);
    output.push_str(unsafe { std::str::from_utf8_unchecked(&vec![0; output_len]) });

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;
        let encoded_block = encode_block(triple);
        output.copy_within(0..4, i * 4 - 4);
    }

    let padding_len = (3 - (len % 3)) % 3;
    output.truncate(len * 4 / 3 + padding_len);
    for _ in 0..padding_len {
        output.pop();
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    // This is a placeholder implementation. A full SSE-based multiplication would require more complex logic.
    let a = u32::from_le_bytes([first, 0, 0, 0]);
    let b = u32::from_le_bytes([second, 0, 0, 0]);
    let result = (a * b).wrapping_add((a * b) >> 8).wrapping_add((a * b) >> 16).wrapping_add((a * b) >> 24);
    result as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    // This is a placeholder implementation. A full SSE-based multiplication would require more complex logic.
    let a = _mm_mullo_epi8(first, second);
    let b = _mm_mullo_epi8(_mm_srli_epi16(first, 8), _mm_srli_epi16(second, 8));
    let c = _mm_mullo_epi8(_mm_srli_epi16(first, 16), _mm_srli_epi16(second, 16));
    let d = _mm_mullo_epi8(_mm_srli_epi16(first, 24), _mm_srli_epi16(second, 24));

    let e = _mm_add_epi8(a, b);
    let f = _mm_add_epi8(c, d);
    let g = _mm_add_epi8(e, f);
    g
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut state_vec = _mm_loadu_si128(state.as_mut_ptr() as *const __m128i);
    let zero = _mm_setzero_si128();

    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_mut_ptr().add(c).cast::<__m128i>());
        let col1 = _mm_shuffle_epi32(col, _MM_SHUFFLE(3, 0, 1, 2));
        let col2 = _mm_shuffle_epi32(col, _MM_SHUFFLE(2, 3, 0, 1));
        let col3 = _mm_shuffle_epi32(col, _MM_SHUFFLE(1, 2, 3, 0));

        let col1 = g_mult_sse(col1, _mm_set1_epi8(0x02));
        let col2 = g_mult_sse(col2, _mm_set1_epi8(0x03));
        let col3 = g_mult_sse(col3, _mm_set1_epi8(0x01));

        let col = _mm_add_epi8(col1, col2);
        let col = _mm_add_epi8(col, col3);

        let col = _mm_xor_si128(col, _mm_loadu_si128(state.as_mut_ptr().add(c).cast::<__m128i>()));
        _mm_storeu_si128(state.as_mut_ptr().add(c).cast::<__m128i>(), col);
    }

    state_vec = _mm_add_epi8(state_vec, zero);
    _mm_storeu_si128(state.as_mut_ptr(), state_vec);
}
