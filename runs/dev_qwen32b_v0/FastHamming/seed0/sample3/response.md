### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let insize = input.len();
    if insize > ((std::usize::MAX >> 4) * 15) {
        return Vec::new();
    }

    let mut reqsize = insize + 14; // Round up to next full block
    reqsize /= 15; // Number of ECC data
    reqsize += insize; // Number of total bytes

    let mut output = Vec::with_capacity(reqsize);
    let mut inbuf = input;

    while inbuf.len() >= 15 {
        let mut block = [0u8; 16];
        hecc_encode_impl(&inbuf[..15].try_into().unwrap(), &mut block);
        output.extend_from_slice(&block);

        inbuf = &inbuf[15..];
    }

    if !inbuf.is_empty() {
        let mut buf = [0u8; 15];
        buf[..inbuf.len()].copy_from_slice(inbuf);
        let mut block = [0u8; 16];
        hecc_encode_impl(&buf, &mut block);
        output.extend_from_slice(&block[..inbuf.len() + 1]);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut [u8; 16]) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let mut out_index = 0;
    let mut in_index = 0;

    for i in 3..=119 {
        if power2 == i {
            power2 *= 2;
            continue;
        }

        if in_index % 8 == 0 {
            data = input[in_index / 8];
            p2 ^= data.count_ones() % 2;
            output[out_index] = data;
            out_index += 1;
        }

        if data & 1 == 1 {
            p1 ^= i as u8;
        }
        data >>= 1;

        in_index += 1;
    }

    p2 ^= p1.count_ones() % 2;

    output[15] = p1 + (p2 << 7);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let insize = input.len();
    if insize % 16 == 1 {
        return None;
    }

    let mut reqsize = insize / 16; // Number of full blocks
    reqsize += (insize % 16 != 0) as usize; // Partial block
    reqsize = insize - reqsize; // Remove ECC info from input size

    let mut output = Vec::with_capacity(reqsize);
    let mut inbuf = input;

    while inbuf.len() >= 16 {
        let mut block = [0u8; 16];
        block.copy_from_slice(&inbuf[..16]);
        let mut decoded_block = [0u8; 15];
        if !hecc_decode_impl(&block, &mut decoded_block) {
            return None;
        }
        output.extend_from_slice(&decoded_block);

        inbuf = &inbuf[16..];
    }

    if !inbuf.is_empty() {
        let mut block = [0u8; 16];
        block[..inbuf.len()].copy_from_slice(inbuf);
        let mut decoded_block = [0u8; 15];
        if !hecc_decode_impl(&block, &mut decoded_block) {
            return None;
        }
        output.extend_from_slice(&decoded_block[..inbuf.len() - 1]);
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

    for i in 0..15 {
        output[i] = input[i];
    }

    for i in 3..=119 {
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

pub fn log2uint8(mut x: u8) -> u8 {
    if x == 0 {
        return 0;
    }
    let mut r = 0;
    while x >>= 1 > 0 {
        r += 1;
    }
    r
}
```

This translation maintains the logic and behavior of the original C code while adhering to safe Rust practices. It avoids using `unsafe` and leverages Rust's standard library functions where possible.