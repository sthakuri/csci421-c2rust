### FILE: src/libwecan.rs

```rust
use std::mem::size_of;

pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

fn compute_indexes(startbit: u16, len: u8, endianness: u8) -> (u16, u16, u16) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
        // Big-endian, compute lsb from msb using dbc bit numbering definition
        msb = startbit;
        for _ in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 7;
            } else {
                current_bit_nr -= 1;
            }
        }
        lsb = current_bit_nr;
    } else {
        // Little-endian, right to left bit numbering from lsb to msb
        lsb = startbit;
        msb = lsb + len - 1;
    }

    (msb, lsb, msb / 8)
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0u64;
    let mut src = &frame[(byte_idx_lsb / 8) as usize..=((byte_idx_msb / 8) + 1) as usize];

    if endianness == MOTOROLA {
        // Big-endian, do a reverse copy of bytes (aka copy and swap)
        for b in src.iter().rev() {
            target <<= 8;
            target |= *b as u64;
        }
    } else {
        // Little-endian, simple bytes copy little-endian -> little-endian
        for b in src.iter() {
            target <<= 8;
            target |= *b as u64;
        }
    }

    target >>= byte_idx_lsb % 8;
    target & ((1 << len) - 1)
}

/// Extract a signal value from a CAN frame.
///
/// * `frame`      – byte slice of the frame data.
/// * `startbit`   – signal start bit.
/// * `len`        – signal length (in bits).
/// * `signedness` – either UNSIGNED or SIGNED.
/// * `endianness` – either INTEL (little-endian) or MOTOROLA (big-endian).
///
/// Returns a u64 value (if the signal is signed, it is already sign‐extended).
pub fn extract(frame: &[u8], startbit: u16, len: u8, signedness: u8, endianness: u8) -> u64 {
    let (msb, lsb, byte_idx_lsb) = compute_indexes(startbit, len, endianness);
    let target = frame_to_local(frame, byte_idx_lsb, msb, endianness);

    if signedness == SIGNED && ((target & (1 << (len - 1))) != 0) {
        // Sign extend if the most significant bit is set
        (-(target as i64) & ((1 << len) - 1)) as u64
    } else {
        target
    }
}

/// Insert a signal value into a CAN frame.
///
/// * `frame`     – mutable byte slice.
/// * `startbit`  – signal start bit.
/// * `len`       – signal length in bits.
/// * `can_value` – signal value (as raw bits).
/// * `endianness`– INTEL or MOTOROLA.
pub fn insert(frame: &mut [u8], startbit: u16, len: u8, can_value: u64, endianness: u8) {
    let (msb, lsb, byte_idx_lsb) = compute_indexes(startbit, len, endianness);
    let mut target = frame_to_local(frame, byte_idx_lsb, msb, endianness);
    let mask = (1 << len) - 1;

    target &= !(mask << startbit);
    target |= (can_value & mask) << startbit;

    let mut src = &mut frame[(byte_idx_lsb / 8) as usize..=((msb / 8) + 1) as usize];
    if endianness == MOTOROLA {
        // Big-endian, reverse order copy (copy and swap)
        for b in src.iter_mut().rev() {
            *b = (target & 0xFF) as u8;
            target >>= 8;
        }
    } else {
        // Little-endian, simple bytes copy
        for b in src.iter_mut() {
            *b = (target & 0xFF) as u8;
            target >>= 8;
        }
    }
}

/// Encode an unsigned 64‑bit physical value into the CAN frame.
pub fn encode_uint64_t(
    frame: &mut [u8],
    phy_value: u64,
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) {
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
}

/// Encode a signed 64‑bit physical value into the CAN frame.
pub fn encode_int64_t(
    frame: &mut [u8],
    phy_value: i64,
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) {
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
}

/// Encode a double‑precision (f64) physical value.
pub fn encode_double(
    frame: &mut [u8],
    phy_value: f64,
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) {
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
}

/// Encode a single‑precision (f32) physical value.
pub fn encode_float(
    frame: &mut [u8],
    phy_value: f32,
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) {
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
}

/// Decode an unsigned 64‑bit value from the CAN frame.
pub fn decode_uint64_t(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> u64 {
    let can_value = extract(frame, startbit, len, UNSIGNED, endianness);
    (can_value * factor + offset).round() as u64
}

/// Decode a signed 64‑bit value from the CAN frame.
pub fn decode_int64_t(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> i64 {
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    (can_value * factor + offset).round() as i64
}

/// Decode a double‑precision (f64) physical value.
pub fn decode_double(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> f64 {
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    can_value * factor + offset
}

/// Decode a single‑precision (f32) physical value.
pub fn decode_float(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> f32 {
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    can_value * factor + offset as f32
}
```

This Rust code translates the provided C library functionality into a safe, idiomatic Rust implementation without using `unsafe`. It includes all the required functions and adheres to the specified rules.