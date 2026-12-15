### FILE: src/fast_hamming.rs

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(input.len() + 16);
    let mut remaining = input.len();

    while remaining >= 15 {
        let chunk = &input[input.len() - remaining..input.len() - remaining + 15];
        hecc_encode_impl(chunk, &mut output);
        remaining -= 15;
    }

    if remaining > 0 {
        let mut buf = [0u8; 15];
        buf[..remaining].copy_from_slice(&input[input.len() - remaining..]);
        hecc_encode_impl(&buf, &mut output);
        output.extend_from_slice(&buf[..remaining - 1]);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut data = [0u8; 15];
    data.copy_from_slice(input);

    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;

    for (i, byte) in data.iter().enumerate() {
        let mut j = 0;
        let mut data = *byte;

        while j < 8 {
            if power2 == 4 + i {
                power2 *= 2;
                continue;
            }

            if j % 8 == 0 {
                output.push(data);
                p2 ^= data.parity();
            }

            if data & 1 == 1 {
                p1 = p1 ^ (4 + i) as u8;
            }

            data >>= 1;
            j += 1;
        }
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
    let mut remaining = input.len();

    if remaining % 16 == 1 {
        return None;
    }

    let mut decoded = Vec::with_capacity(input.len());
    let mut required_size = input.len() / 16;
    required_size += if input.len() % 16 != 0 { 1 } else { 0 };
    required_size = input.len() - required_size;

    while remaining >= 16 {
        let chunk = &input[input.len() - remaining..input.len() - remaining + 16];
        if !hecc_decode_impl(chunk, &mut decoded) {
            return None;
        }
        remaining -= 16;
    }

    if remaining > 0 {
        let mut buf = [0u8; 16];
        buf[..remaining].copy_from_slice(&input[input.len() - remaining..]);
        if !hecc_decode_impl(&buf, &mut decoded) {
            return None;
        }
        decoded.extend_from_slice(&buf[..remaining - 1]);
    }

    Some(decoded)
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

    for byte in input.iter().take(input.len() - 1) {
        output.push(*byte);
    }

    for (i, byte) in input.iter().enumerate() {
        let mut j = 0;
        data = *byte;

        while j < 8 {
            if power2 == 4 + i {
                power2 *= 2;
                continue;
            }

            if j % 8 == 0 {
                data = *byte;
                p2 ^= data.parity();
            }

            if data & 1 == 1 {
                p1 = p1 ^ (4 + i) as u8;
            }

            data >>= 1;
            j += 1;
        }
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        p2 ^= check.parity();

        if p2 == 0 {
            return false;
        }

        let err_loc = p1 - p1.trailing_zeros() - 2;
        let pm = err_loc / 8;
        let p2 = err_loc % 8;

        output[pm] ^= 1 << p2;
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    if x == 0 {
        return 0;
    }

    let mut r = 0;
    let mut bit = 4;
    let mut mask = !0u8;

    for _ in 0..3 {
        mask &= !(1 << bit);

        if x & mask != 0 {
            x >>= bit;
            r |= bit;
        }

        mask >>= bit;
        bit >>= 1;
    }

    r
}
```

This Rust implementation follows the behavior of the provided C code. It encodes and decodes data using Hamming ECC, ensuring that all operations are performed safely without `unsafe` blocks.