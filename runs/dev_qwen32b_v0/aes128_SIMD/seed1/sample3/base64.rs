use crate::aes::{NB};

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len + 1);

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | (octet_c as u32);

        output.push(BASE64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize] as char);
    }

    let padding_count = (3 - (len % 3)) % 3;
    for _ in 0..padding_count {
        output.pop();
        output.push('=');
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    unimplemented!()
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    unimplemented!()
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    unimplemented!()
}
