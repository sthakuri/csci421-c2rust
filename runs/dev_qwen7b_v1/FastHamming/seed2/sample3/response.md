### FILE: src/fast_hamming.rs

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(cmp::max(input.len() + 14, input.len()));
    let mut insize = input.len();

    while insize >= 15 {
        let mut buf = [0u8; 15];
        buf.copy_from_slice(&input[..15]);
        hecc_encode_impl(&buf, &mut output);
        input = &input[15..];
        insize -= 15;
    }

    if insize > 0 {
        let mut buf = [0u8; 15];
        buf[..insize].copy_from_slice(input);
        hecc_encode_impl(&buf, &mut output);
        output.extend_from_slice(&buf[..insize]);
    }

    output.push(log2uint8(output[output.len() - 1]));
    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let insize = input.len() * 8;

    for (i, byte) in input.iter().enumerate() {
        if power2 == (i + 3) {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            output.push(data);
            p2 ^= data.count_ones();
        }

        if byte & 1 == 1 {
            p1 ^= (i + 3) as u8;
        }
        data = (*byte >> 1) | ((data << 1) & 0xFF);
    }

    p2 ^= data.count_ones();

    #[cfg(not(debug_assertions))]
    p2 ^= data.count_ones();

    output.push(p1 + (p2 << 7));
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut input = input.to_vec();
    if input.pop()? & 0x80 == 0 {
        return None;
    }

    let mut output = Vec::with_capacity(input.len());
    let mut insize = input.len();

    while insize >= 16 {
        let mut buf = [0u8; 16];
        buf.copy_from_slice(&input[..16]);
        if !hecc_decode_impl(&buf, &mut output)? {
            return None;
        }
        input = &input[16..];
        insize -= 16;
    }

    if insize > 0 {
        let mut buf = [0u8; 16];
        buf[..insize].copy_from_slice(input);
        if !hecc_decode_impl(&buf, &mut output)? {
            return None;
        }
        output.extend_from_slice(&buf[..insize - 1]);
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

    let check = input[input.len() - 1];

    for byte in &input[..input.len() - 1] {
        output.push(*byte);
    }

    let insize = input.len() * 8;

    for (i, byte) in input.iter().enumerate() {
        if power2 == (i + 3) {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            data = *byte;
            p2 ^= data.count_ones();
        }

        if byte & 1 == 1 {
            p1 ^= (i + 3) as u8;
        }
        data = (*byte >> 1) | ((data << 1) & 0xFF);
    }

    p1 ^= check & 0x7F;

    if p1 != 0 {
        let pm = check;
        p2 ^= pm.count_ones();

        if p2 == 0 || (p1 & (p1 - 1)) != 0 {
            return false;
        }

        p2 = p1 - log2uint8(p1) - 2;
        let pm = p2 / 8;
        let p2 = p2 % 8;

        output[pm] ^= 1 << p2;
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    if x == 0 {
        return 0;
    }

    let mut count = 0;
    let mut value = x;

    while value > 1 {
        value >>= 1;
        count += 1;
    }

    count
}
```