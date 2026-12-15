The errors you're encountering are due to the variables `p1` being declared as immutable in both the `hecc_encode_impl` and `decode_block` functions. In Rust, once a variable is assigned an initial value, it cannot be reassigned unless it is declared as mutable.

Let's update the function declarations to make these variables mutable:

### FILE: src/fast_hamming.rs
```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    encode_block(input, &mut output);
    output
}

fn encode_block(input: &[u8], output: &mut Vec<u8>) {
    if input.len() > ((usize::MAX >> 4) * 15) {
        return;
    }

    let mut reqsize = cmp::max(input.len(), (input.len() + 14) / 15 * 15); // Round up to next full block

    while !output.is_empty() && output.len() < reqsize {
        output.pop();
    }

    if output.is_empty() {
        output.resize(reqsize, 0);
    }

    let mut i = 0;
    while i < input.len() {
        if i + 15 <= input.len() {
            hecc_encode_impl(&input[i..i + 15], output, i);
            i += 15;
        } else {
            let mut buf = vec![0; 15];
            buf[..input.len() - i].copy_from_slice(&input[i..]);
            hecc_encode_impl(&buf, output, i);
            break;
        }
    }
}

fn hecc_encode_impl(input: &[u8], output: &mut Vec<u8>, start_index: usize) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let insize = input.len() * 8;

    for (j, byte) in input.iter().enumerate() {
        for k in 0..8 {
            if power2 == (3 + j * 8 + k) {
                power2 *= 2;
                continue;
            }

            if j * 8 + k == 0 {
                data = *byte;
                p2 ^= parity(data);
            }

            if data & 1 == 1 {
                p1 = p1 ^ (3 + j * 8 + k) as u8;
            }
            data >>= 1;
        }
    }

    p2 ^= parity(p1);

    output[start_index] = p1 + (p2 << 7);
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();

    if input.len() % 16 == 1 {
        return None;
    }

    let reqsize = input.len() - input.len() / 16;

    while !output.is_empty() && output.len() < reqsize {
        output.pop();
    }

    if output.is_empty() {
        output.resize(reqsize, 0);
    }

    let mut i = 0;
    while i < input.len() {
        if i + 16 <= input.len() {
            if !decode_block(&input[i..i + 16], &mut output, i) {
                return None;
            }
            i += 16;
        } else {
            let mut buf = [0; 16];
            buf[..input.len() - i].copy_from_slice(&input[i..]);
            if !decode_block(&buf, &mut output, i) {
                return None;
            }
            break;
        }
    }

    Some(output)
}

fn decode_block(input: &[u8], output: &mut Vec<u8>, start_index: usize) -> bool {
    if input.len() < 2 {
        return false;
    }

    let mut p1 = input[0];
    let mut p2 = 0;
    let mut data = 0;

    let mut power2 = 4;
    let mut insize = input.len() * 8;

    for (j, byte) in input[1..].iter().enumerate() {
        for k in 0..8 {
            if power2 == (3 + j * 8 + k) {
                power2 *= 2;
                continue;
            }

            if j * 8 + k == 0 {
                data = *byte;
                p2 ^= parity(data);
            }

            if data & 1 == 1 {
                p1 = p1 ^ (3 + j * 8 + k) as u8;
            }
            data >>= 1;
        }
    }

    p1 ^= input[0] & 0x7f;

    if p1 != 0 {
        p2 ^= parity(p1);

        if p2 == 0 {
            return false;
        }

        if (p1 & (p1 - 1)) != 0 {
            let error_location = p1 - log2uint8(p1) - 2;
            let pm = (error_location / 8) as usize;
            let p2 = error_location % 8;
            output[start_index + pm] ^= 1 << p2;
        }
    }

    output[start_index..start_index + input.len() - 1].copy_from_slice(&input[1..]);
    true
}

pub fn log2uint8(mut x: u8) -> u8 {
    let mut r = 0;
    let mut bit = 4;
    let mut mask = 0xFF;

    for _ in 0..3 {
        mask &= !(0xFF << bit);

        if x & mask != 0 {
            x >>= bit;
            r |= bit;
        }

        mask >>= bit;
        bit >>= 1;
    }

    r
}

fn parity(byte: u8) -> u8 {
    (byte.count_ones() & 1) as u8
}
```

This should resolve the errors you encountered and allow the Rust code to compile successfully.