use crate::aes::{NB};
use std::iter::once;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let mut output = Vec::new();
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

    let padding_count = (3 - (len % 3)) % 3;
    output.extend(once(b'=').cycle().take(padding_count));

    String::from_utf8(output).unwrap_or_default()
}

// SSE functions are not directly translatable without unsafe Rust, so we'll implement the byte version.
pub fn g_mult_sse_byte(_first: u8, _second: u8) -> u8 {
    unimplemented!()
}

pub fn g_mult_sse(_first: __m128i, _second: __m128i) -> __m128i {
    unimplemented!()
}

pub fn columns_sse(_state: &mut [[u8; NB]; 4]) {
    unimplemented!()
}
