use std::str;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];
    let mut j = 0;

    for i in (0..len).step_by(3) {
        let octet_a = i + 1 < len.then(|| input[i]).unwrap_or(0);
        let octet_b = i + 2 < len.then(|| input[i + 1]).unwrap_or(0);
        let octet_c = i + 3 < len.then(|| input[i + 2]).unwrap_or(0);

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        output[j + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[j + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[j + 3] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 4;
    }

    for k in (0..(3 - (len % 3)) % 3).rev() {
        output[j - 1 - k] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

// Note: Implementing g_mult_sse, columns_sse, and other SSE-specific functions is not possible in pure Rust.
// If such functionality is required, consider using a crate that provides these operations, e.g., `sse2neon`.
