use crate::aes::{NB};

const BASE64_TABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len);

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output.push(BASE64_TABLE[((triple >> 18) & 0x3F) as usize]);
        output.push(BASE64_TABLE[((triple >> 12) & 0x3F) as usize]);
        output.push(BASE64_TABLE[((triple >> 6) & 0x3F) as usize]);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize]);
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output.pop();
        output.push('=');
    }

    output
}

pub fn g_mult_sse_byte(_first: u8, _second: u8) -> u8 {
    // SSE operations are not implemented in this translation
    // as we are avoiding unsafe code.
    unimplemented!()
}

pub fn g_mult_sse(_first: __m128i, _second: __m128i) -> __m128i {
    // SSE operations are not implemented in this translation
    // as we are avoiding unsafe code.
    unimplemented!()
}

pub fn columns_sse(_state: &mut [[u8; NB]; 4]) {
    // SSE operations are not implemented in this translation
    // as we are avoiding unsafe code.
    unimplemented!()
}
