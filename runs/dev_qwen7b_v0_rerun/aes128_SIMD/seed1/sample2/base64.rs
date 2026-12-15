use std::str;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        let octet_b = if i + 1 < len { input[i + 1] } else { 0 };
        let octet_c = if i + 2 < len { input[i + 2] } else { 0 };

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        output[j + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[j + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[j + 3] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 4;
        i += 3;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    str::from_utf8(&output).unwrap().to_string()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;

    for i in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set {
            first ^= 0x1B;
        }

        second >>= 1;
    }

    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();

    for i in 0..8 {
        if _mm_movemask_epi8(_mm_and_si128(second, _mm_set1_epi8(1))) != 0 {
            p = _mm_xor_si128(p, first);
        }

        let hi_bit_set = _mm_movemask_epi8(_mm_and_si128(first, _mm_set1_epi8(0x80)));
        first = _mm_slli_epi8(first, 1);

        if hi_bit_set != 0 {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1B));
        }

        second = _mm_srli_epi8(second, 1);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_ptr() as *const __m128i).extract(c);
        let mul_2 = g_mult_sse(col, _mm_set1_epi8(0x02));
        let mul_3 = g_mult_sse(col, _mm_set1_epi8(0x03));
        let mul_3_inv = g_mult_sse(mul_3, _mm_set1_epi8(0x09));
        let mul_2_inv = g_mult_sse(mul_2, _mm_set1_epi8(0x0D));

        temp_state[0][c] = mul_2_inv ^ mul_3 ^ col;
        temp_state[1][c] = mul_3_inv ^ mul_2 ^ col;
        temp_state[2][c] = mul_2_inv ^ mul_3_inv ^ col;
        temp_state[3][c] = mul_3 ^ mul_2_inv ^ col;
    }

    for i in 0..4 {
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, _mm_loadu_si128(temp_state[i].as_ptr() as *const __m128i));
    }
}
