use crate::aes::{NB};
pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 12) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 6) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 1;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    unsafe {
        String::from_utf8_unchecked(output.into_iter().take(output_len).collect())
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            result ^= first.rotate_left(i);
        }
        carry = if first & 0x80 == 0x80 { 0x1B } else { 0 };
        first <<= 1;
        second >>= 1;
    }
    result ^ carry
}
