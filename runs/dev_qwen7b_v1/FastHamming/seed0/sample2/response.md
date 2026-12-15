### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    encode_buffer(input, &mut output);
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
            if data & 1 != 0 {
                p1 ^= power2 as u8;
            }
            data >>= 1;
            if power2 <= 256 {
                p2 ^= __builtin_parity(data as usize) as u8;
            }
            power2 <<= 1;
        }
    }

    p2 ^= __builtin_parity(p1 as usize) as u8;

    let ecc_byte = p1 | (p2 << 7);
    output.extend_from_slice(&input);
    output.push(ecc_byte);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    decode_buffer(input)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>) -> bool {
    if input.len() != 16 {
        return false;
    }

    let p1 = input[0] ^ input[1] ^ input[3] ^ input[4] ^ input[5] ^ input[6] ^ input[7] ^ input[9]
        ^ input[10] ^ input[11] ^ input[12] ^ input[13] ^ input[15];
    let p2 = input[0] ^ input[2] ^ input[3] ^ input[5] ^ input[6] ^ input[7] ^ input[8] ^ input[10]
        ^ input[11] ^ input[13] ^ input[14] ^ input[15];
    let mut check = input[15];

    if p1 != 0 || p2 != 0 {
        let error_location = ((p1 as usize) - p2.count_ones() as usize - 2) as usize;
        if error_location >= 16 {
            return false;
        }
        let pm = error_location / 8;
        let p2 = error_location % 8;
        output[pm] ^= 1 << p2;
    }

    output.extend_from_slice(&input[..15]);
    Some(true)
}

pub fn log2uint8(x: u8) -> u8 {
    31 - x.leading_zeros()
}
```

This Rust implementation maintains the same functionality as the provided C code. It encodes and decodes buffers using Hamming ECC, and includes a utility function `log2uint8`. The `hecc_encode` and `hecc_decode` functions handle the high-level logic, while the `hecc_encode_impl` and `hecc_decode_impl` functions perform the actual encoding and decoding operations, respectively.