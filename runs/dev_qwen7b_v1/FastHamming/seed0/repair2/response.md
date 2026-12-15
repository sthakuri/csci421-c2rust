### FILE: src/fast_hamming.rs
```rust
use std::cmp::{max, min};
use std::mem::size_of;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut encoded = Vec::new();
    let mut out_size = 0;

    let req_size = calculate_required_size(input.len());
    encoded.resize(req_size, 0);
    out_size = req_size;

    hecc_encode_impl(input, &mut encoded, &mut out_size);

    encoded.truncate(out_size);
    encoded
}

fn hecc_encode_impl(input: &[u8], output: &mut Vec<u8>, out_size: &mut usize) {
    let num_full_blocks = input.len() / 15;
    let partial_block_size = input.len() % 15;

    for i in 0..num_full_blocks {
        hecc_encode_block(&input[i * 15..i * 15 + 15], output, out_size);
    }

    if partial_block_size > 0 {
        let mut buf = vec![0u8; 15];
        buf[..partial_block_size].copy_from_slice(&input[num_full_blocks * 15..]);
        hecc_encode_block(&buf, output, out_size);
    }
}

fn hecc_encode_block(block: &[u8], output: &mut Vec<u8>, out_size: &mut usize) {
    let mut p1 = 0;
    let mut p2 = 0;
    let mut data = 0;

    let mut i = 3;
    let mut j = 0;

    while j < block.len() * 8 {
        if i == 4 || i == 8 || i == 16 || i == 32 || i == 64 || i == 128 || i == 256 {
            i <<= 1;
            continue;
        }

        if j % 8 == 0 {
            data = block[j / 8];
            p2 ^= parity(data);
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;
        j += 1;
    }

    p2 ^= parity(p1);
    let ecc_byte = p1 + (p2 << 7);
    output.push(ecc_byte);
    *out_size += 1;
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut decoded = Vec::new();
    let mut out_size = 0;

    let req_size = calculate_required_size(input.len());
    decoded.resize(req_size, 0);
    out_size = req_size;

    if hecc_decode_impl(input, &mut decoded, &mut out_size) {
        decoded.truncate(out_size);
        Some(decoded)
    } else {
        None
    }
}

fn hecc_decode_impl(input: &[u8], output: &mut Vec<u8>, out_size: &mut usize) -> bool {
    let num_full_blocks = input.len() / 16;
    let partial_block_size = input.len() % 16;

    for i in 0..num_full_blocks {
        if !hecc_decode_block(&input[i * 16..i * 16 + 16], output, out_size) {
            return false;
        }
    }

    if partial_block_size > 0 {
        let mut buf = vec![0u8; 16];
        buf[..partial_block_size].copy_from_slice(&input[num_full_blocks * 16..]);
        if !hecc_decode_block(&buf, output, out_size) {
            return false;
        }
    }

    true
}

fn hecc_decode_block(block: &[u8], output: &mut Vec<u8>, out_size: &mut usize) -> bool {
    if block.len() < 2 {
        return false;
    }

    let mut p1 = 0;
    let mut p2 = 0;
    let mut data = 0;

    let mut i = 3;
    let mut j = 0;

    while j < 120 {
        if i == 4 || i == 8 || i == 16 || i == 32 || i == 64 || i == 128 || i == 256 {
            i <<= 1;
            continue;
        }

        if j % 8 == 0 {
            data = block[j / 8];
            p2 ^= parity(data);
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;
        j += 1;
    }

    let check = block[15];
    let pm = check;
    p1 ^= pm & 0x7f;

    if p1 != 0 {
        p2 ^= parity(pm);

        if p2 == 0 {
            return false;
        }

        if p1 & (p1 - 1) != 0 {
            let error_location = p1 - log2uint8(p1) - 2;
            let pm = error_location / 8;
            let p2 = error_location % 8;
            output[pm as usize] ^= 1 << p2;
        }
    }

    output.extend_from_slice(&block[..15]);
    *out_size += 15;
    true
}

pub fn log2uint8(x: u8) -> u8 {
    31 - x.leading_zeros() as u8
}

fn parity(byte: u8) -> u8 {
    let ones = byte.count_ones();
    if ones % 2 == 0 {
        0
    } else {
        1
    }
}

fn calculate_required_size(input_len: usize) -> usize {
    let full_blocks = input_len / 15;
    let partial_block = input_len % 15;
    let ecc_bytes = full_blocks + if partial_block > 0 { 1 } else { 0 };
    input_len + ecc_bytes
}
```

These changes should resolve the compilation error you encountered. The primary issue was with indexing a `Vec<u8>` with a `u8`, which has been corrected by casting the index to `usize`.