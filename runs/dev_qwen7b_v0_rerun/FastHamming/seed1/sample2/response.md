### FILE: src/fast_hamming.rs

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(input.len() + 15);
    encode_blocks(input, &mut output);
    output
}

fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    let mut p1 = 0;
    let mut p2 = 0;

    let mut data = [0; 15];
    data.copy_from_slice(input);

    for i in 3..data.len() {
        if is_power_of_two(i as u32) {
            continue;
        }

        if (i - 3) % 8 == 0 {
            output.push(data[(i - 3) / 8]);
            p2 ^= parity(data[(i - 3) / 8]);
        }

        if data[(i - 3) / 8] & 1 << ((i - 3) % 8) != 0 {
            p1 ^= i as u8;
        }
    }

    p2 ^= parity(p1);

    if p1 == 0 && p2 == 0 {
        output.push(p1 | (p2 << 7));
    } else if p1 == 0 && p2 != 0 {
        output.push(p1 | (p2 << 7));
    } else if p1 != 0 && p2 == 0 {
        output.push(p1 | (p2 << 7));
    } else {
        let error_location = find_error_location(p1, p2);
        let byte_index = error_location / 8;
        let bit_index = error_location % 8;
        data[byte_index] ^= 1 << bit_index;
        output.extend_from_slice(&data);
    }
}

/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(input.len());
    decode_blocks(input, &mut output);
    Some(output)
}

fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>) -> bool {
    if input.len() != 16 {
        return false;
    }

    let mut p1 = 0;
    let mut p2 = 0;

    let mut data = [0; 16];
    data.copy_from_slice(input);

    for i in 3..data.len() {
        if is_power_of_two(i as u32) {
            continue;
        }

        if (i - 3) % 8 == 0 {
            p2 ^= parity(data[(i - 3) / 8]);
        }

        if data[(i - 3) / 8] & 1 << ((i - 3) % 8) != 0 {
            p1 ^= i as u8;
        }
    }

    p1 ^= data[data.len() - 1] & 0x7F;
    p2 ^= parity(data[data.len() - 1]);

    if p1 != 0 || p2 != 0 {
        let error_location = find_error_location(p1, p2);
        let byte_index = error_location / 8;
        let bit_index = error_location % 8;
        data[byte_index] ^= 1 << bit_index;
    }

    output.extend_from_slice(&data[..data.len() - 1]);
    true
}

pub fn log2uint8(x: u8) -> u8 {
    match x {
        0 => 0,
        _ => 31 - x.leading_zeros() as u8,
    }
}

fn encode_blocks(input: &[u8], output: &mut Vec<u8>) {
    let mut remainder = input.len();
    let mut offset = 0;

    while remainder > 0 {
        if remainder >= 15 {
            let mut buffer = [0; 15];
            buffer.copy_from_slice(&input[offset..offset + 15]);
            hecc_encode_impl(&buffer, output);
            remainder -= 15;
            offset += 15;
        } else {
            let mut buffer = [0; 15];
            buffer[..remainder].copy_from_slice(&input[offset..offset + remainder]);
            hecc_encode_impl(&buffer, output);
            break;
        }
    }
}

fn decode_blocks(input: &[u8], output: &mut Vec<u8>) {
    let mut remainder = input.len();
    let mut offset = 0;

    while remainder > 0 {
        if remainder >= 16 {
            let mut buffer = [0; 16];
            buffer.copy_from_slice(&input[offset..offset + 16]);
            if hecc_decode_impl(&buffer, output) {
                remainder -= 16;
                offset += 16;
            } else {
                return;
            }
        } else {
            let mut buffer = [0; 16];
            buffer[..remainder].copy_from_slice(&input[offset..offset + remainder]);
            if hecc_decode_impl(&buffer, output) {
                break;
            } else {
                return;
            }
        }
    }
}

fn is_power_of_two(x: u32) -> bool {
    x.count_ones() == 1
}

fn parity(x: u8) -> u8 {
    x.count_ones() % 2
}

fn find_error_location(p1: u8, p2: u8) -> usize {
    let error_byte = p2 as usize;
    let error_bit = p1 as usize;
    error_byte * 8 + error_bit
}
```

### FILE: src/fast_hamming.h

```rust
use std::cmp;

/// Encodes the input buffer using Hamming ECC encoding.
pub fn hecc_encode(input: &[u8]) -> Vec<u8> {
    unimplemented!()
}
fn hecc_encode_impl(input: &[u8; 15], output: &mut Vec<u8>) {
    unimplemented!()
}
/// Decodes the input buffer using Hamming ECC decoding.
pub fn hecc_decode(input: &[u8]) -> Option<Vec<u8>> {
    unimplemented!()
}
fn hecc_decode_impl(input: &[u8; 16], output: &mut Vec<u8>) -> bool {
    unimplemented!()
}
pub fn log2uint8(x: u8) -> u8 {
    unimplemented!()
}
```