### FILE: src/fast_hamming.rs

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(cmp::max(input.len(), 1));
    
    let mut insize = input.len();
    let mut outbuf_pos = 0;

    while insize >= 15 {
        let mut buf = [0u8; 15];
        buf.copy_from_slice(&input[outbuf_pos..outbuf_pos + 15]);
        hecc_encode_impl(&buf, &mut output);
        
        outbuf_pos += 15;
        insize -= 15;
    }

    if insize > 0 {
        let mut buf = [0u8; 15];
        buf[..insize].copy_from_slice(&input[outbuf_pos..]);
        hecc_encode_impl(&buf, &mut output);
        
        output.extend_from_slice(&buf[..insize + 1]);
    }

    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    let insize = input.len() * 8;

    for i in 0..insize {
        if power2 == (i + 1) {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            output.push(data);
            p2 ^= parity(data);
        }

        if input[i / 8] & (1 << (7 - i % 8)) != 0 {
            p1 ^= (i + 1) as u8;
        }
    }

    p2 ^= parity(p1);

    output.push(p1 | (p2 << 7));
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::new();

    let mut insize = input.len();
    let mut outbuf_pos = 0;

    while insize >= 16 {
        let mut buf = [0u8; 16];
        buf.copy_from_slice(&input[outbuf_pos..outbuf_pos + 16]);

        if !hecc_decode_impl(&buf, &mut output) {
            return None;
        }
        
        outbuf_pos += 16;
        insize -= 16;
    }

    if insize > 0 {
        let mut buf = [0u8; 16];
        buf[..insize].copy_from_slice(&input[outbuf_pos..]);
        buf[insize] = 0;

        if !hecc_decode_impl(&buf, &mut output) {
            return None;
        }
        
        output.extend_from_slice(&buf[..insize]);
    }

    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>) -> bool {
    if input.len() < 2 {
        return false;
    }

    let p1 = input[input.len() - 1] & 0x7F;
    let mut p2 = 0;

    let mut power2 = 4;
    let mut data = 0;

    for i in 0..input.len() - 1 {
        output.push(input[i]);
    }

    let insize = (input.len() - 1) * 8;

    for i in 0..insize {
        if power2 == (i + 1) {
            power2 *= 2;
            continue;
        }

        if i % 8 == 0 {
            data = output[output.len() - 1];
            p2 ^= parity(data);
        }

        if data & (1 << (7 - i % 8)) != 0 {
            p1 ^= (i + 1) as u8;
        }
    }

    p1 ^= input[input.len() - 1] & 0x7F;

    if p1 != 0 {
        p2 ^= parity(input[input.len() - 1]);
        if p2 == 0 || (p1 & (p1 - 1)) != 0 {
            return false;
        }

        let error_location = p1 - log2uint8(p1) - 2;
        let byte_index = error_location / 8;
        let bit_index = error_location % 8;

        output[byte_index] ^= 1 << bit_index;
    }

    true
}

pub fn log2uint8(x: u8) -> u8 {
    x.leading_zeros().reverse_bits().leading_zeros().saturating_sub(31)
}

fn parity(byte: u8) -> u8 {
    (byte.count_ones() & 1) as u8
}
```

### FILE: src/fast_hamming_test.rs

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hecc_encode_decode() {
        let input = b"Hello, World!";
        let encoded = hecc_encode(input);
        assert_eq!(encoded.len(), input.len() + 1);
        let decoded = hecc_decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_hecc_encode_decode_short() {
        let input = b"A";
        let encoded = hecc_encode(input);
        assert_eq!(encoded.len(), input.len() + 1);
        let decoded = hecc_decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_hecc_encode_decode_empty() {
        let input = b"";
        let encoded = hecc_encode(input);
        assert_eq!(encoded.len(), input.len() + 1);
        let decoded = hecc_decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_hecc_decode_error() {
        let input = vec![0x00; 16];
        let encoded = hecc_encode(&input);
        assert_eq!(encoded.len(), input.len() + 1);
        let decoded = hecc_decode(&encoded);
        assert!(decoded.is_none());
    }
}
```