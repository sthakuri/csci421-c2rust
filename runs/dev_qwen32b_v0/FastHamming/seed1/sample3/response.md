Let's implement the missing parts of the Rust code to match the behavior of the provided C code. We'll start by implementing the helper functions and then move on to the main encoding and decoding functions.

### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let insize = input.len();

    if insize > ((std::usize::MAX >> 4) * 15) {
        return output;
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    output.resize(reqsize, 0);

    let mut inbuf = input;
    let mut outbuf = &mut output[..];
    let mut outsize = 0;

    while inbuf.len() >= 15 {
        hecc_encode_impl(&inbuf[..15].try_into().unwrap(), outbuf);

        inbuf = &inbuf[15..];
        outbuf = &mut outbuf[16..];
        outsize += 16;
    }

    if !inbuf.is_empty() {
        let mut buf = [0u8; 15];
        buf[..inbuf.len()].copy_from_slice(inbuf);

        hecc_encode_impl(&buf, outbuf);

        outsize += inbuf.len() + 1;
    }

    output.truncate(outsize);
    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1: u8 = 0;
    let mut p2: u8 = 0;

    let mut power2 = 4;
    let mut data: u8 = 0;

    let insize = input.len() * 8;

    let mut in_iter = input.iter().copied().peekable();
    let mut out_iter = output.iter_mut();

    for i in 3..insize {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            data = in_iter.next().unwrap_or(0);
            p2 ^= data.count_ones() as u8 % 2;
        }

        if data & 1 == 1 {
            p1 = p1 ^ i as u8;
        }
        data >>= 1;
    }

    p2 ^= p1.count_ones() as u8 % 2;

    *out_iter.next().unwrap() = p1 + (p2 << 7);

    for &byte in input {
        *out_iter.next().unwrap() = byte;
    }
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let insize = input.len();

    if insize % 16 == 1 {
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += if insize % 16 == 0 { 0 } else { 1 }; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    output.resize(reqsize, 0);

    let mut inbuf = input;
    let mut outbuf = &mut output[..];
    let mut outsize = 0;

    while inbuf.len() >= 16 {
        if !hecc_decode_impl(&inbuf[..16].try_into().unwrap(), outbuf) {
            return None;
        }

        inbuf = &inbuf[16..];
        outbuf = &mut outbuf[15..];
        outsize += 15;
    }

    if !inbuf.is_empty() {
        let mut buf = [0u8; 16];
        buf[..inbuf.len()].copy_from_slice(inbuf);

        if !hecc_decode_impl(&buf, &mut buf[..inbuf.len() - 1]) {
            return None;
        }

        outbuf[..inbuf.len() - 1].copy_from_slice(&buf[..inbuf.len() - 1]);

        outsize += inbuf.len() - 1;
    }

    output.truncate(outsize);
    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>) -> bool {
    if input.len() < 2 {
        return false;
    }

    let mut p1: u8 = 0;
    let mut p2: u8 = 0;

    let mut power2 = 4;
    let mut data: u8 = 0;

    let insize = input.len() * 8 - 8; // Exclude the last byte which is the check byte

    let check = input[input.len() - 1];

    for i in 0..input.len() - 1 {
        output[i] = input[i];
    }

    let mut in_iter = input.iter().copied().take(insize / 8).peekable();

    for i in 3..insize {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            data = in_iter.next().unwrap_or(0);
            p2 ^= data.count_ones() as u8 % 2;
        }

        if data & 1 == 1 {
            p1 = p1 ^ i as u8;
        }
        data >>= 1;
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        // Check overall message parity
        let pm = check;
        p2 ^= pm.count_ones() as u8 % 2;

        if p2 == 0 {
            // At least two errors ...
            return false;
        }

        // Check for non-power of two in p1:
        // A power of two means one of the parity bits that's wrong
        if p1 & (p1 - 1) != 0 {
            // Calculate error location
            let p2 = p1 - log2uint8(p1) - 2;
            let pm = p2 / 8;
            let p2 = p2 % 8;

            // Actually fix that error
            output[pm as usize] ^= 1 << p2;
        }
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    match x {
        0 => 0,
        _ => 31 - x.leading_zeros() as u8,
    }
}
```

This Rust code mirrors the logic of the provided C code while adhering to Rust's safety guarantees. It uses the `count_ones` method to replace the C `__builtin_parity` function, and it calculates the logarithm base 2 using `leading_zeros`. The `hecc_encode` and `hecc_decode` functions handle the encoding and decoding processes, respectively, and return appropriate results based on the success of the operations.