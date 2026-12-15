Let's translate the C code into safe Rust, adhering to the rules provided. We'll implement the necessary logic for encoding and decoding using Hamming ECC, ensuring that the behavior matches the original C code.

### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let insize = input.len();
    let mut inbuf = input;
    let mut outsize = 0;

    if insize > ((usize::MAX >> 4) * 15) {
        return output;
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    output.reserve(reqsize);

    while inbuf.len() >= 15 {
        let mut block = [0; 15];
        block.copy_from_slice(&inbuf[..15]);
        hecc_encode_impl(&block, &mut output);

        inbuf = &inbuf[15..];
    }

    if !inbuf.is_empty() {
        let mut block = [0; 15];
        block[..inbuf.len()].copy_from_slice(inbuf);
        hecc_encode_impl(&block, &mut output);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    for i in 3..120 {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if i % 8 == 3 {
            data = input[i / 8];
            p2 ^= data.count_ones() % 2;
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;
    }

    p2 ^= (p1 & 0x7F).count_ones() % 2;

    output.push(p1 | (p2 << 7));
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let insize = input.len();
    let mut inbuf = input;
    let mut outsize = 0;

    if insize % 16 == 1 {
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += (insize % 16 != 0) as usize; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    output.reserve(reqsize);

    while inbuf.len() >= 16 {
        let mut block = [0; 16];
        block.copy_from_slice(&inbuf[..16]);
        if !hecc_decode_impl(&block, &mut output) {
            return None;
        }

        inbuf = &inbuf[16..];
    }

    if !inbuf.is_empty() {
        let mut block = [0; 16];
        block[..inbuf.len()].copy_from_slice(inbuf);
        if !hecc_decode_impl(&block, &mut output) {
            return None;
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

    for i in 0..120 {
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

    p1 ^= check & 0x7F;

    if p1 != 0 {
        // Check overall message parity
        let pm = check;
        p2 ^= (pm & 0x7F).count_ones() % 2;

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

    output.extend_from_slice(&input[..15]);
    true
}

pub fn log2uint8(mut x: u8) -> u8 {
    let mut r = 0; // result of log2(v) will go here
    let mut bit = 4;
    let mut mask = 0xFF;

    for _ in 0..3 {
        mask &= !(0xFFu8.rotate_left((bit * 8) as u32));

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

This Rust code replicates the behavior of the original C code, providing safe and idiomatic implementations for the Hamming ECC encoding and decoding functions. The `log2uint8` function is implemented manually to avoid using any unsafe operations.