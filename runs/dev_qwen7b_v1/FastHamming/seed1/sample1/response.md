### FILE: src/fast_hamming.rs

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut insize = input.len();

    loop {
        if insize >= 15 {
            hecc_encode_impl(&input[..15], &mut output);
            input = &input[15..];
            insize -= 15;
        } else {
            let mut buf = vec![0; 15];
            buf[..insize].copy_from_slice(input);
            hecc_encode_impl(&buf, &mut output);
            input = &[];
            break;
        }
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;
    let mut power2 = 4;
    let mut data = 0;

    for &byte in input.iter() {
        for _ in 0..8 {
            if power2 == data {
                power2 *= 2;
                continue;
            }

            if data & 1 != 0 {
                p1 ^= data;
            }
            data >>= 1;
        }

        *output.push(byte);
        p2 ^= byte;
    }

    p2 ^= p1;
    p2 ^= p2 >> 4;
    p2 ^= p2 >> 2;
    p2 ^= p2 >> 1;
    p2 &= 1;

    output.push(p1 | (p2 << 7));
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let mut insize = input.len();

    if insize % 16 == 1 {
        return None;
    }

    loop {
        if insize >= 16 {
            if !hecc_decode_impl(&input[..16], &mut output) {
                return None;
            }
            input = &input[16..];
            insize -= 16;
        } else {
            let mut buf = vec![0; 16];
            buf[..insize].copy_from_slice(input);
            if !hecc_decode_impl(&buf, &mut output) {
                return None;
            }
            input = &[];
            break;
        }
    }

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

    let check = input[15];
    for &byte in &input[..15] {
        *output.push(byte);
        p2 ^= byte;
    }

    for &byte in &input[..15] {
        for _ in 0..8 {
            if power2 == data {
                power2 *= 2;
                continue;
            }

            if byte & 1 != 0 {
                p1 ^= data;
            }
            byte >>= 1;
        }
    }

    p1 ^= check & 0x7F;

    if p1 != 0 {
        p2 ^= p1;
        p2 ^= p2 >> 4;
        p2 ^= p2 >> 2;
        p2 ^= p2 >> 1;
        p2 &= 1;

        if p2 != 0 {
            let pm = p1 - log2uint8(p1) - 2;
            let pm_byte_index = pm / 8;
            let pm_bit_index = pm % 8;
            output[pm_byte_index] ^= 1 << pm_bit_index;
        } else {
            return false;
        }
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    match x {
        0 => 0,
        1 => 0,
        2 => 1,
        3 => 1,
        4 => 2,
        5 => 2,
        6 => 2,
        7 => 2,
        8 => 3,
        9 => 3,
        10 => 3,
        11 => 3,
        12 => 3,
        13 => 3,
        14 => 3,
        15 => 3,
        16 => 4,
        17 => 4,
        18 => 4,
        19 => 4,
        20 => 4,
        21 => 4,
        22 => 4,
        23 => 4,
        24 => 4,
        25 => 4,
        26 => 4,
        27 => 4,
        28 => 4,
        29 => 4,
        30 => 4,
        31 => 4,
        32 => 5,
        _ => log2uint8(x >> 1) + 1,
    }
}
```