use crate::aes::{NB};
use std::str;

pub static BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0; output_len];

    let mut i = 0;
    while i < len {
        let octet_a = if i < len as usize { input[i] as u32 } else { 0 };
        let octet_b = if i + 1 < len as usize { input[i + 1] as u32 } else { 0 };
        let octet_c = if i + 2 < len as usize { input[i + 2] as u32 } else { 0 };

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;

        output[i / 4 * 4] = BASE64_TABLE[(triple >> 18) as usize];
        output[i / 4 * 4 + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[i / 4 * 4 + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[i / 4 * 4 + 3] = BASE64_TABLE[(triple & 0x3F) as usize];

        i += 3;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - 1 - k] = b'=';
    }

    unsafe {
        str::from_utf8_unchecked(&output).to_string()
    }
}
