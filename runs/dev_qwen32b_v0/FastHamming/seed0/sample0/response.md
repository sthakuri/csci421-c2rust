Let's translate the C code into safe, idiomatic Rust by implementing the provided interface files. We'll start with the `fast_hamming.rs` file.

### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut outsize = 0;
    let mut output = Vec::new();
    let insize = input.len();

    if insize > ((usize::MAX >> 4) * 15) {
        return output;
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    output.resize(reqsize, 0);

    let mut inbuf = input;
    let mut outbuf = &mut output[..];

    while inbuf.len() >= 15 {
        hecc_encode_impl(&inbuf[..15].try_into().unwrap(), outbuf);

        inbuf = &inbuf[15..];
        outbuf = &mut outbuf[16..];
    }

    if !inbuf.is_empty() {
        let mut buf = [0; 15];
        buf[..inbuf.len()].copy_from_slice(inbuf);
        hecc_encode_impl(&buf, outbuf);

        outbuf[inbuf.len()] = 0;
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut [u8; 16]) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    for (i, &byte) in input.iter().enumerate() {
        if power2 == i * 8 + 3 {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            data = byte;
            p2 ^= data.count_ones() % 2;
        }

        for j in 0..8 {
            if data & 1 == 1 {
                p1 ^= i * 8 + j + 3;
            }
            data >>= 1;
        }
    }

    p2 ^= p1.count_ones() % 2;

    output[..15].copy_from_slice(input);
    output[15] = (p1 & 0x7F) | ((p2 & 1) << 7);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut outsize = 0;
    let mut output = Vec::new();
    let insize = input.len();

    if insize % 16 == 1 { // This indicates a truncated message
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += if insize % 16 == 0 { 0 } else { 1 }; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    output.resize(reqsize, 0);

    let mut inbuf = input;
    let mut outbuf = &mut output[..];

    while inbuf.len() >= 16 {
        if !hecc_decode_impl(&inbuf[..16].try_into().unwrap(), outbuf) {
            return None;
        }

        inbuf = &inbuf[16..];
        outbuf = &mut outbuf[15..];
    }

    if !inbuf.is_empty() {
        let mut buf = [0; 16];
        buf[..inbuf.len()].copy_from_slice(inbuf);
        if !hecc_decode_impl(&buf, &mut buf[..15]) {
            return None;
        }

        outbuf[..inbuf.len() - 1].copy_from_slice(&buf[..inbuf.len() - 1]);
    }

    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut [u8; 15]) -> bool {
    if input.len() < 2 {
        return false;
    }

    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let check = input[15];

    for (i, &byte) in input[..15].iter().enumerate() {
        output[i] = byte;

        if i % 8 == 0 {
            data = byte;
            p2 ^= data.count_ones() % 2;
        }

        for j in 0..8 {
            if data & 1 == 1 {
                p1 ^= i * 8 + j + 3;
            }
            data >>= 1;
        }
    }

    p1 ^= check & 0x7F;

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
            let p2_value = p1 - log2uint8(p1) - 2;
            let pm = p2_value / 8;
            let p2 = p2_value % 8;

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

    for bit in [4, 2, 1].iter() {
        if v & (0xFF << bit) != 0 {
            v >>= bit;
            r += bit;
        }
    }

    r
}
```

This Rust code provides a safe, idiomatic translation of the provided C code, adhering to the rules specified. It includes the necessary logic for encoding and decoding with Hamming ECC, as well as a helper function to compute the base-2 logarithm of an 8-bit integer.