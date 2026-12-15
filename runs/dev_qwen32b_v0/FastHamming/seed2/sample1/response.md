### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let insize = input.len();
    if insize > ((usize::MAX >> 4) * 15) {
        return Vec::new();
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    let mut outbuf = vec![0; reqsize];
    let mut outsize = 0;

    let mut inbuf = input;
    while inbuf.len() >= 15 {
        let mut block = [0; 15];
        block.copy_from_slice(&inbuf[..15]);
        hecc_encode_impl(&block, &mut outbuf[outsize..]);

        inbuf = &inbuf[15..];
        outsize += 16;
    }

    if !inbuf.is_empty() {
        let mut block = [0; 15];
        block[..inbuf.len()].copy_from_slice(inbuf);
        hecc_encode_impl(&block, &mut outbuf[outsize..]);

        outsize += inbuf.len() + 1;
    }

    outbuf.truncate(outsize);
    outbuf
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut [u8]) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    for i in 3..=119 {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if i % 8 == 3 {
            data = input[(i / 8) - 1];
            p2 ^= data.count_ones() % 2;
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;
    }

    p2 ^= p1.count_ones() % 2;

    output[0..15].copy_from_slice(input);
    output[15] = p1 + (p2 << 7);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let insize = input.len();
    if insize % 16 == 1 { // This indicates a truncated message
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += if insize % 16 == 0 { 0 } else { 1 }; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    let mut outbuf = vec![0; reqsize];
    let mut outsize = 0;

    let mut inbuf = input;
    while inbuf.len() >= 16 {
        let mut block = [0; 16];
        block.copy_from_slice(&inbuf[..16]);
        if !hecc_decode_impl(&block, &mut outbuf[outsize..]) {
            return None;
        }

        inbuf = &inbuf[16..];
        outsize += 15;
    }

    if !inbuf.is_empty() {
        let mut block = [0; 16];
        block[..inbuf.len()].copy_from_slice(inbuf);
        if !hecc_decode_impl(&block, &mut outbuf[outsize..]) {
            return None;
        }

        outsize += inbuf.len() - 1;
    }

    outbuf.truncate(outsize);
    Some(outbuf)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut [u8]) -> bool {
    if input.len() < 2 {
        return false;
    }

    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let check = input[15];

    for i in 0..15 {
        output[i] = input[i];
    }

    for i in 3..=119 {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if i % 8 == 3 {
            data = input[(i / 8) - 1];
            p2 ^= data.count_ones() % 2;
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        // Check overall message parity
        let pm = check;
        p2 ^= pm.count_ones() % 2;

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
    (0..8).rev().find(|&i| (x & (1 << i)) != 0).unwrap_or(0)
}
```

This Rust translation maintains the logic and behavior of the original C code while adhering to Rust's safety guarantees and idioms. It avoids using `unsafe` and relies solely on the standard library.