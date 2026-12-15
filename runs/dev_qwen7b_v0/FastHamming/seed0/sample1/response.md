### FILE: src/fast_hamming.rs

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(input.len() * 16 / 15);
    let mut out_size = 0;

    while input.len() >= 15 {
        hecc_encode_impl(&input[..15], &mut output);
        input = &input[15..];
        output.extend(vec![0; 1]);
        out_size += 16;
    }

    if !input.is_empty() {
        let mut buf = [0; 15];
        buf[..input.len()].copy_from_slice(input);
        hecc_encode_impl(&buf, &mut output);
        output.extend(vec![0; input.len()]);
        out_size += input.len();
    }

    output.resize(out_size, 0);
    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;
    let mut data = 0;

    let mut i = 3;
    let mut j = 0;
    let mut power2 = 4;

    for byte in input.iter().map(|&b| b) {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if j % 8 == 0 {
            output.push(data);
            p2 ^= parity(byte);
        }

        if byte & 1 == 1 {
            p1 = p1 ^ (i as u8);
        }
        data >>= 1;
        j += 1;
    }

    p1 ^= parity(output.last().unwrap_or(&0));
    output.pop();

    p2 ^= parity(p1);
    p2 ^= p2 >> 4;
    p2 ^= p2 >> 2;
    p2 ^= p2 >> 1;
    p2 &= 1;

    output.push(p1 | (p2 << 7));
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() % 16 == 1 {
        return None;
    }

    let mut output = Vec::with_capacity((input.len() * 15) / 16);
    let mut out_size = 0;

    let num_full_blocks = input.len() / 16;
    let partial_block_size = input.len() % 16;
    let total_input_size = input.len() - num_full_blocks;

    if total_input_size < 16 {
        let mut buf = [0; 16];
        buf[..total_input_size].copy_from_slice(input);
        if !hecc_decode_impl(&buf, &mut output) {
            return None;
        }
        output.resize(total_input_size - 1, 0);
        out_size += total_input_size - 1;
    } else {
        for _ in 0..num_full_blocks {
            if !hecc_decode_impl(&input[out_size..out_size + 16], &mut output) {
                return None;
            }
            output.extend(vec![0; 15]);
            out_size += 16;
        }
    }

    output.resize(out_size, 0);
    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>) -> bool {
    if input.len() < 2 {
        return false;
    }

    let mut p1 = 0;
    let mut p2 = 0;
    let mut data = 0;
    let mut insize = input.len() - 1;
    let mut check = input[insize];

    for byte in &input[..insize] {
        output.push(*byte);
    }

    let mut i = 3;
    let mut j = 0;
    let mut power2 = 4;

    while j < insize * 8 {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if j % 8 == 0 {
            data = input[j / 8];
            p2 ^= parity(data);
        }

        if data & 1 == 1 {
            p1 = p1 ^ (i as u8);
        }
        data >>= 1;
        j += 1;
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        p2 ^= parity(check);
        p2 ^= p2 >> 4;
        p2 ^= p2 >> 2;
        p2 ^= p2 >> 1;
        p2 &= 1;

        if p2 == 0 {
            return false;
        }

        if p1 & (p1 - 1) != 0 {
            let err_loc = p1 - log2uint8(p1) - 2;
            let pm = err_loc / 8;
            let p2 = err_loc % 8;
            output[pm] ^= 1 << p2;
        }
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    let mut r = 0;
    let mut bit = 4;
    let mut mask = !0;

    for _ in 0..3 {
        mask &= !(!0 << bit);

        if x & mask != 0 {
            x >>= bit;
            r |= bit;
        }

        mask >>= bit;
        bit >>= 1;
    }

    r
}

fn parity(byte: u8) -> u8 {
    let mut p = byte;
    p ^= p >> 1;
    p ^= p >> 2;
    p ^= p >> 4;
    p & 1
}
```