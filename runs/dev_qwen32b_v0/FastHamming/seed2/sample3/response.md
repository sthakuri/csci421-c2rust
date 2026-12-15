### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut insize = input.len();
    let mut inbuf = input;

    if insize > ((usize::MAX >> 4) * 15) {
        return output; // Return an empty vector if the input size is too large
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    output.reserve(reqsize);

    while insize >= 15 {
        let mut block_output = vec![0; 16];
        hecc_encode_impl(&inbuf[..15].try_into().unwrap(), &mut block_output);
        output.extend_from_slice(&block_output);

        inbuf = &inbuf[15..];
        insize -= 15;
    }

    if insize > 0 {
        let mut buf = [0; 15];
        buf[..insize].copy_from_slice(inbuf);
        let mut block_output = vec![0; insize + 1];
        hecc_encode_impl(&buf, &mut block_output);
        output.extend_from_slice(&block_output);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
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
            p2 ^= data.count_ones() as u8 % 2;
        }

        if data & 1 != 0 {
            p1 ^= i as u8;
        }
        data >>= 1;
    }

    p2 ^= p1.count_ones() as u8 % 2;

    output.extend_from_slice(input);
    output.push(p1 + (p2 << 7));
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let mut insize = input.len();
    let mut inbuf = input;

    if insize % 16 == 1 {
        return None; // Truncated message
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += if insize % 16 == 0 { 0 } else { 1 }; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    output.reserve(reqsize);

    while insize >= 16 {
        let mut block_output = vec![0; 15];
        if !hecc_decode_impl(&inbuf[..16].try_into().unwrap(), &mut block_output) {
            return None;
        }
        output.extend_from_slice(&block_output);

        inbuf = &inbuf[16..];
        insize -= 16;
    }

    if insize > 0 {
        let mut buf = [0; 16];
        buf[..insize].copy_from_slice(inbuf);
        let mut block_output = vec![0; insize - 1];
        if !hecc_decode_impl(&buf, &mut block_output) {
            return None;
        }
        output.extend_from_slice(&block_output);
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

    for i in 0..15 {
        output.push(input[i]);
    }

    for i in 3..=119 {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if i % 8 == 3 {
            data = input[(i / 8) - 1];
            p2 ^= data.count_ones() as u8 % 2;
        }

        if data & 1 != 0 {
            p1 ^= i as u8;
        }
        data >>= 1;
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        // Check overall message parity
        let pm = check;
        p2 ^= pm.count_ones() as u8 % 2;

        if p2 == 0 {
            // At least two errors
            return false;
        }

        // Check for non-power of two in p1:
        // A power of two means one of the parity bits that's wrong
        if p1 & (p1 - 1) != 0 {
            // Calculate error location
            let p2_val = p1 - log2uint8(p1) - 2;
            let pm = p2_val / 8;
            let p2_val = p2_val % 8;

            // Actually fix that error
            output[pm as usize] ^= 1 << p2_val;
        }
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    (0..8).find(|&i| x & (1 << i) != 0).map_or(0, |i| 7 - i)
}
```

This Rust code replicates the behavior of the provided C code, implementing the Hamming ECC encoding and decoding functions while adhering to the rules specified. The `log2uint8` function calculates the logarithm base 2 of an 8-bit unsigned integer, which is used in the error correction process.