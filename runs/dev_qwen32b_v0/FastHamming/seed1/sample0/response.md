### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let insize = input.len();
    if insize > ((usize::MAX >> 4) * 15) {
        return vec![];
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    let mut output = vec![0; reqsize];
    let mut outsize = 0;

    let mut inbuf = input;
    let mut outbuf = &mut output[..];

    while inbuf.len() >= 15 {
        let mut block = [0; 15];
        block.copy_from_slice(&inbuf[..15]);
        hecc_encode_impl(&block, outbuf);

        inbuf = &inbuf[15..];
        outbuf = &mut outbuf[16..];
        outsize += 16;
    }

    if !inbuf.is_empty() {
        let mut block = [0; 15];
        block[..inbuf.len()].copy_from_slice(inbuf);
        hecc_encode_impl(&block, outbuf);

        outsize += inbuf.len() + 1;
    }

    output.truncate(outsize);
    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut [u8]) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let mut out_index = 0;
    let mut in_index = 0;

    for i in 3..((input.len() * 8) + 3) {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if in_index % 8 == 0 {
            data = input[in_index / 8];
            p2 ^= data.count_ones() % 2;
            in_index += 1;
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;
    }

    p2 ^= (p1.count_ones() % 2) as u8;

    output[out_index] = p1;
    output[out_index + 1] = p2 << 7;
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let insize = input.len();
    if insize % 16 == 1 { // This indicates a truncated message
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += (insize % 16 > 0) as usize; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    let mut output = vec![0; reqsize];
    let mut outsize = 0;

    let mut inbuf = input;
    let mut outbuf = &mut output[..];

    while inbuf.len() >= 16 {
        let mut block = [0; 16];
        block.copy_from_slice(&inbuf[..16]);
        if !hecc_decode_impl(&block, outbuf) {
            return None;
        }

        inbuf = &inbuf[16..];
        outbuf = &mut outbuf[15..];
        outsize += 15;
    }

    if !inbuf.is_empty() {
        let mut block = [0; 16];
        block[..inbuf.len()].copy_from_slice(inbuf);
        if !hecc_decode_impl(&block, outbuf) {
            return None;
        }

        outsize += inbuf.len() - 1;
    }

    output.truncate(outsize);
    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut [u8]) -> bool {
    if input.len() < 2 {
        return false;
    }

    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let check = input[input.len() - 1];

    for i in 0..(input.len() - 1) {
        output[i] = input[i];
    }

    for i in 3..((input.len() - 1) * 8 + 3) {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            data = input[i / 8];
            p2 ^= data.count_ones() % 2;
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        let pm = check;
        p2 ^= (pm.count_ones() % 2) as u8;

        if p2 == 0 {
            // At least two errors ...
            return false;
        }

        // Check for non-power of two in p1:
        // A power of two means one of the parity bits that's wrong
        if p1 & (p1 - 1) != 0 {
            // Calculate error location
            p2 = p1 - log2uint8(p1) - 2;
            let pm = p2 / 8;
            p2 = p2 % 8;

            // Actually fix that error
            output[pm as usize] ^= 1 << p2;
        }
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    if x == 0 {
        return 0;
    }
    let mut r = 0;
    let mut v = x;
    let mut mask = 0b10000000;

    while v != 0 {
        if v & mask != 0 {
            break;
        }
        r += 1;
        mask >>= 1;
    }

    7 - r
}
```

This translation maintains the public interface as defined in the C project and provides a safe, idiomatic Rust implementation that closely follows the logic of the original C code. The `hecc_encode` and `hecc_decode` functions handle the main logic, while `hecc_encode_impl` and `hecc_decode_impl` manage the encoding and decoding of individual blocks. The `log2uint8` function is implemented to calculate the logarithm base 2 of an 8-bit integer, which is used in error correction.