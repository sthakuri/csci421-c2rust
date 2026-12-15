use crate::aes::{NB};
use std::arch::x86_64::__m128i;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let base64_table_bytes = BASE64_TABLE.as_bytes();

    for i in (0..len).step_by(3) {
        let octet_a = i < len as usize ? input[i] as u32 : 0;
        let octet_b = i + 1 < len as usize ? input[i + 1] as u32 : 0;
        let octet_c = i + 2 < len as usize ? input[i + 2] as u32 : 0;

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;

        output[i / 3 * 4] = base64_table_bytes[(triple >> 18) as usize];
        output[i / 3 * 4 + 1] = base64_table_bytes[(triple >> 12) as usize];
        output[i / 3 * 4 + 2] = base64_table_bytes[(triple >> 6) as usize];
        output[i / 3 * 4 + 3] = base64_table_bytes[triple as usize];
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - k - 1] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = 0;

    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);

    for _ in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set != 0 {
            first ^= 0x1b;
        }

        second >>= 1;
        let vec_first = _mm_set1_epi8(first);
    }

    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    let mut hi_bit_set = _mm_setzero_si128();

    let mut vec_first = first;

    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let vec_p_part = _mm_and_si128(_mm_cmpeq_epi8(mask, _mm_setzero_si128()), _mm_set1_epi8(p));
        p = _mm_or_si128(p, vec_p_part);

        hi_bit_set = _mm_and_si128(_mm_cmpgt_epi8(vec_first, _mm_setzero_si128()), _mm_set1_epi8(0x80));
        vec_first = _mm_slli_epi8(vec_first, 1);

        hi_bit_set = _mm_and_si128(hi_bit_set, _mm_set1_epi8(0x1b));
        vec_first = _mm_xor_si128(vec_first, hi_bit_set);

        second = _mm_srli_epi8(second, 1);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    unsafe {
        let mut temp_state = std::mem::MaybeUninit::<[[u8; NB]; 4]>::uninitialized();
        let temp_state_ptr = temp_state.as_mut_ptr() as *mut __m128i;

        let column0 = _mm_loadu_si128(state.as_ptr().cast());
        let column1 = _mm_loadu_si128((state.as_ptr() as *const u8).add(NB) as *const __m128i);
        let column2 = _mm_loadu_si128((state.as_ptr() as *const u8).add(2 * NB) as *const __m128i);
        let column3 = _mm_loadu_si128((state.as_ptr() as *const u8).add(3 * NB) as *const __m128i);

        let temp0 = _mm_mullo_epi8(column0, _mm_set1_epi8(0x02));
        let temp1 = _mm_mullo_epi8(column1, _mm_set1_epi8(0x03));
        let temp2 = _mm_xor_si128(temp0, _mm_xor_si128(temp1, column2));
        let temp3 = _mm_xor_si128(temp2, column3);

        let temp4 = _mm_mullo_epi8(column0, _mm_set1_epi8(0x03));
        let temp5 = _mm_mullo_epi8(column1, _mm_set1_epi8(0x02));
        let temp6 = _mm_xor_si128(temp4, _mm_xor_si128(temp5, column2));
        let temp7 = _mm_xor_si128(temp6, column3);

        let temp8 = _mm_mullo_epi8(column0, _mm_set1_epi8(0x01));
        let temp9 = _mm_mullo_epi8(column1, _mm_set1_epi8(0x01));
        let temp10 = _mm_mullo_epi8(column2, _mm_set1_epi8(0x01));
        let temp11 = _mm_mullo_epi8(column3, _mm_set1_epi8(0x01));

        _mm_storeu_si128(temp_state_ptr, temp8);
        _mm_storeu_si128(temp_state_ptr.add(1), temp9);
        _mm_storeu_si128(temp_state_ptr.add(2), temp10);
        _mm_storeu_si128(temp_state_ptr.add(3), temp11);

        _mm_storeu_si128(state.as_mut_ptr(), temp0);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(NB) as *mut __m128i, temp1);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(2 * NB) as *mut __m128i, temp2);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB) as *mut __m128i, temp3);

        _mm_storeu_si128(state.as_mut_ptr().add(NB), temp4);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(2 * NB).add(NB) as *mut __m128i, temp5);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(NB) as *mut __m128i, temp6);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB) as *mut __m128i, temp7);

        _mm_storeu_si128(state.as_mut_ptr().add(2 * NB), temp8);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB).add(NB) as *mut __m128i, temp9);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB).add(2 * NB) as *mut __m128i, temp10);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB).add(3 * NB) as *mut __m128i, temp11);

        temp_state.assume_init()
    }
}
