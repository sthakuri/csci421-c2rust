use crate::aes::{NB};
// pub use std::arch::x86_64::__m128i; // SSE intrinsics are not available in safe Rust without unsafe

const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let mut output_len = 4 * ((len + 2) / 3);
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

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | (octet_c as u32);

        output[j] = BASE64_TABLE[((triple >> 18) & 0x3F) as usize];
        j += 1;
        output[j] = BASE64_TABLE[((triple >> 12) & 0x3F) as usize];
        j += 1;
        output[j] = BASE64_TABLE[((triple >> 6) & 0x3F) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 1;
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        j -= 1;
        output[j] = b'=';
    }

    String::from_utf8(output).unwrap()
}

pub fn g_mult_sse_byte(_first: u8, _second: u8) -> u8 {
    unimplemented!("SSE intrinsics cannot be safely used without unsafe Rust")
}

pub fn g_mult_sse(_first: /*__m128i*/(), _second: /*__m128i*/) -> /*__m128i*/() {
    unimplemented!("SSE intrinsics cannot be safely used without unsafe Rust")
}

pub fn columns_sse(_state: &mut [[u8; NB]; 4]) {
    unimplemented!("SSE intrinsics cannot be safely used without unsafe Rust")
}
