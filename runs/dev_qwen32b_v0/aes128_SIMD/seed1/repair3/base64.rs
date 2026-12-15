const BASE64_TABLE: [char; 64] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P',
    'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', 'a', 'b', 'c', 'd', 'e', 'f',
    'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v',
    'w', 'x', 'y', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '+', '/',
];

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len);

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        let octet_b = if i + 1 < len { input[i + 1] } else { 0 };
        let octet_c = if i + 2 < len { input[i + 2] } else { 0 };

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output.push(BASE64_TABLE[((triple >> 18) & 0x3F) as usize]);
        output.push(BASE64_TABLE[((triple >> 12) & 0x3F) as usize]);
        output.push(BASE64_TABLE[((triple >> 6) & 0x3F) as usize]);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize]);

        i += 3;
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output.pop();
        output.push('=');
    }

    output
}

pub fn g_mult_sse_byte(_first: u8, _second: u8) -> u8 {
    unimplemented!() // SSE operations are not translated here as we are avoiding unsafe Rust
}

pub fn g_mult_sse(_first: std::arch::x86_64::__m128i, _second: std::arch::x86_64::__m128i) -> std::arch::x86_64::__m128i {
    unimplemented!() // SSE operations are not translated here as we are avoiding unsafe Rust
}

pub fn columns_sse(_state: &mut [[u8; super::aes::NB]; super::aes::NB]) {
    unimplemented!() // SSE operations are not translated here as we are avoiding unsafe Rust
}
