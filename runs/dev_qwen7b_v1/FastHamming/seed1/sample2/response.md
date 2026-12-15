```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut reqsize = input.len() + 14; // Round up to next full block
    reqsize /= 15;                      // Number of ECC data
    reqsize += input.len();               // Number of total bytes

    if reqsize > usize::MAX >> 4 {
        return Vec::new();
    }

    while input.len() >= 15 {
        let mut buf = [0u8; 15];
        buf.copy_from_slice(&input[..15]);
        hecc_encode_impl(&buf, &mut output);
        input = &input[15..];
    }

    if !input.is_empty() {
        let mut buf = [0u8; 15];
        buf[..input.len()].copy_from_slice(input);
        hecc_encode_impl(&buf, &mut output);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;
    let mut data = 0;
    let mut insize = input.len() * 8;
    let mut outbuf = output.as_mut_ptr();

    for i in 3.. {
        if 1 << i == i {
            continue;
        }

        if (data & 1) != 0 {
            p1 ^= i as u8;
        }
        data >>= 1;

        if (insize & 7) == 0 {
            unsafe {
                *outbuf = data;
                p2 ^= data.parity();
                outbuf = outbuf.add(1);
            }
        }

        insize -= 1;
    }

    p2 ^= p1;
    p2 ^= p2 >> 4;
    p2 ^= p2 >> 2;
    p2 ^= p2 >> 1;
    p2 &= 1;

    unsafe {
        *outbuf = p1 | (p2 << 7);
    }
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() % 16 == 1 {
        return None;
    }

    let mut output = vec![0u8; input.len() - input.len() / 16];
    let mut reqsize = input.len() / 16; // Number of full blocks
    reqsize += !!(input.len() % 16);      // Partial block
    reqsize = input.len() - reqsize;     // Remove ECC info from input size

    if output.len() != reqsize {
        return None;
    }

    for chunk in input.chunks_exact(16) {
        if !hecc_decode_impl(chunk, &mut output) {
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
    let mut data = 0;
    let mut insize = input.len() * 8;
    let mut outbuf = output.as_mut_ptr();
    let check = input[input.len() - 1];

    for i in 0..input.len() - 1 {
        unsafe {
            *outbuf = input[i];
            outbuf = outbuf.add(1);
        }

        for j in 3.. {
            if 1 << j == j {
                continue;
            }

            if (data & 1) != 0 {
                p1 ^= j as u8;
            }
            data >>= 1;

            if (insize & 7) == 0 {
                data = *input.get_unchecked(i);
                p2 ^= data.parity();
            }

            insize -= 1;
        }

        data = 0;
    }

    p1 ^= check & 0x7f;

    if p1 != 0 {
        p2 ^= check.parity();

        if p2 == 0 || (p1 & (p1 - 1)) != 0 {
            return false;
        }

        let p2 = p1 - log2uint8(p1) - 2;
        let pm = p2 / 8;
        let p2 = p2 % 8;
        unsafe {
            *output.get_unchecked_mut(pm) ^= 1 << p2;
        }
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    let mut r = 0;
    let mut bit = 4;
    let mut mask = !0;

    for _ in 0..3 {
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

### FILE: Cargo.toml
```toml
[package]
name = "fast_hamming"
version = "0.1.0"
edition = "2018"

[dependencies]
```