### FILE: src/fast_hamming.rs

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut outsize = 0;
    let reqsize = calculate_encoded_size(input.len());

    if input.len() > reqsize {
        return output;
    }

    while input.len() >= 15 {
        let mut temp_buf = [0u8; 15];
        temp_buf.copy_from_slice(&input[..15]);
        hecc_encode_impl(&temp_buf, &mut output);
        input = &input[15..];
    }

    if !input.is_empty() {
        let mut temp_buf = [0u8; 15];
        temp_buf[..input.len()].copy_from_slice(input);
        hecc_encode_impl(&temp_buf, &mut output);
    }

    output.resize(reqsize, 0);
    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;
    let mut power2 = 4;
    let mut data = 0;

    for &byte in input.iter() {
        data = byte;
        for _ in 0..8 {
            if data & 1 == 1 {
                p1 ^= power2;
            }
            data >>= 1;
            if power2 <= 31 {
                power2 <<= 1;
            }
        }
        p2 ^= __builtin_parity(byte);
    }

    p2 ^= __builtin_parity(p1);
    output.push(p1);
    output.extend_from_slice(input);
    output.push((p2 << 7) | p1);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let mut outsize = 0;
    let reqsize = input.len() - (input.len() / 16);

    if input.len() % 16 == 1 {
        return None;
    }

    while input.len() >= 16 {
        let mut temp_buf = [0u8; 16];
        temp_buf.copy_from_slice(&input[..16]);
        if !hecc_decode_impl(&temp_buf, &mut output) {
            return None;
        }
        input = &input[16..];
    }

    if !input.is_empty() {
        let mut temp_buf = [0u8; 16];
        temp_buf[..input.len()].copy_from_slice(input);
        if !hecc_decode_impl(&temp_buf, &mut output) {
            return None;
        }
    }

    output.truncate(reqsize);
    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>) -> bool {
    if input.len() < 2 {
        return false;
    }

    let mut p1 = 0;
    let mut p2 = 0;
    let mut power2 = 4;
    let mut data = 0;

    let check = input[input.len() - 1];
    let mut decoded_data = vec![0u8; 15];
    decoded_data.copy_from_slice(&input[..15]);

    for &byte in decoded_data.iter() {
        data = byte;
        for _ in 0..8 {
            if data & 1 == 1 {
                p1 ^= power2;
            }
            data >>= 1;
            if power2 <= 31 {
                power2 <<= 1;
            }
        }
        p2 ^= __builtin_parity(byte);
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        p2 ^= __builtin_parity(check);
        if p2 != 0 {
            if p1 & (p1 - 1) != 0 {
                let pm = p2 / 8;
                let p2 = p2 % 8;
                decoded_data[pm] ^= 1 << p2;
            }
        } else {
            return false;
        }
    }

    output.extend(decoded_data);
    true
}

pub fn log2uint8(x: u8) -> u8 {
    if x == 0 {
        return 0;
    }
    let mut count = 0;
    let mut value = x;
    while value > 1 {
        value >>= 1;
        count += 1;
    }
    count
}

fn calculate_encoded_size(input_size: usize) -> usize {
    let full_blocks = input_size / 15;
    let partial_block = if input_size % 15 != 0 { 1 } else { 0 };
    input_size + full_blocks + partial_block
}
```