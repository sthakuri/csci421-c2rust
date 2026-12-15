### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let insize = input.len();
    
    if insize > (usize::MAX >> 4) * 15 {
        return output;
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    output.reserve(reqsize);

    let mut inbuf = input;
    let mut insize = insize;

    while insize >= 15 {
        let mut block_output = [0u8; 16];
        hecc_encode_impl(&inbuf[..15], &mut block_output);
        output.extend_from_slice(&block_output);

        inbuf = &inbuf[15..];
        insize -= 15;
    }

    if insize > 0 {
        let mut buf = [0u8; 15];
        buf[..insize].copy_from_slice(inbuf);
        let mut block_output = [0u8; 16];
        hecc_encode_impl(&buf, &mut block_output);
        output.extend_from_slice(&block_output[..insize + 1]);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut [u8; 16]) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    for (i, &byte) in input.iter().enumerate() {
        data = byte;
        for j in 0..8 {
            if power2 == i * 8 + j + 3 {
                power2 *= 2;
                continue;
            }

            if j == 0 {
                output[i] = data;
                p2 ^= data.count_ones() as u8 & 1;
            }

            if data & 1 != 0 {
                p1 ^= (i * 8 + j + 3) as u8;
            }
            data >>= 1;
        }
    }

    p2 ^= p1.count_ones() as u8 & 1;

    output[15] = p1 + (p2 << 7);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let insize = input.len();

    if insize % 16 == 1 {
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += usize::from(insize % 16 > 0); // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    output.reserve(reqsize);

    let mut inbuf = input;
    let mut insize = insize;

    while insize >= 16 {
        let mut block_output = [0u8; 15];
        if !hecc_decode_impl(&inbuf[..16], &mut block_output) {
            return None;
        }
        output.extend_from_slice(&block_output);

        inbuf = &inbuf[16..];
        insize -= 16;
    }

    if insize > 0 {
        let mut buf = [0u8; 16];
        buf[..insize].copy_from_slice(inbuf);
        let mut block_output = [0u8; 15];
        if !hecc_decode_impl(&buf, &mut block_output) {
            return None;
        }
        output.extend_from_slice(&block_output[..insize - 1]);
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

    output.copy_from_slice(&input[..15]);

    for (i, &byte) in input[..15].iter().enumerate() {
        data = byte;
        for j in 0..8 {
            if power2 == i * 8 + j + 3 {
                power2 *= 2;
                continue;
            }

            if j == 0 {
                p2 ^= data.count_ones() as u8 & 1;
            }

            if data & 1 != 0 {
                p1 ^= (i * 8 + j + 3) as u8;
            }
            data >>= 1;
        }
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        // Check overall message parity
        let pm = check;
        p2 ^= pm.count_ones() as u8 & 1;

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

This translation maintains the functionality and structure of the original C code while adhering to Rust's safety guarantees and idioms. It avoids the use of `unsafe` and relies solely on the Rust standard library.