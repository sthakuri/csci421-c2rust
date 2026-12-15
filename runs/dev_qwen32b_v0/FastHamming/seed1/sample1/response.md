### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut insize = input.len();
    let mut inbuf = input;

    if insize > ((usize::MAX >> 4) * 15) {
        return output;
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    output.reserve(reqsize);

    while insize >= 15 {
        let mut block_output = [0; 16];
        hecc_encode_impl(&inbuf[..15].try_into().unwrap(), &mut block_output);
        output.extend_from_slice(&block_output);

        inbuf = &inbuf[15..];
        insize -= 15;
    }

    if insize > 0 {
        let mut block_input = [0; 15];
        block_input[..insize].copy_from_slice(inbuf);
        let mut block_output = [0; 16];
        hecc_encode_impl(&block_input, &mut block_output);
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
        p2 ^= data.count_ones() as u8;

        for j in 0..8 {
            let bit_pos = i * 8 + j + 1;
            if power2 == bit_pos {
                power2 *= 2;
                continue;
            }

            if data & 1 == 1 {
                p1 ^= bit_pos as u8;
            }
            data >>= 1;
        }
    }

    p2 ^= (p1.count_ones() as u8) & 1;

    output[..15].copy_from_slice(input);
    output[15] = p1 | ((p2 & 1) << 7);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let mut insize = input.len();
    let mut inbuf = input;

    if insize % 16 == 1 {
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += (insize % 16 != 0) as usize; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    output.reserve(reqsize);

    while insize >= 16 {
        let mut block_output = [0; 15];
        if !hecc_decode_impl(&inbuf[..16].try_into().unwrap(), &mut block_output) {
            return None;
        }
        output.extend_from_slice(&block_output);

        inbuf = &inbuf[16..];
        insize -= 16;
    }

    if insize > 0 {
        let mut block_input = [0; 16];
        block_input[..insize].copy_from_slice(inbuf);
        let mut block_output = [0; 15];
        if !hecc_decode_impl(&block_input, &mut block_output) {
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

    for (i, &byte) in input.iter().enumerate().take(15) {
        data = byte;
        p2 ^= data.count_ones() as u8;

        for j in 0..8 {
            let bit_pos = i * 8 + j + 1;
            if power2 == bit_pos {
                power2 *= 2;
                continue;
            }

            if data & 1 == 1 {
                p1 ^= bit_pos as u8;
            }
            data >>= 1;
        }
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        let pm = check;
        p2 ^= (pm.count_ones() as u8) & 1;

        if p2 == 0 {
            return false;
        }

        if (p1 & (p1 - 1)) != 0 {
            let p2 = p1 - log2uint8(p1) - 2;
            let pm = p2 / 8;
            let p2 = p2 % 8;

            output[pm as usize] ^= 1 << p2;
        }
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    (0..8).find(|&i| x & (1 << i) != 0).map_or(0, |i| 7 - i)
}
```

This translation maintains the logic and structure of the original C code while adhering to Rust's safety and idioms. It avoids using `unsafe` and relies solely on the Rust standard library.