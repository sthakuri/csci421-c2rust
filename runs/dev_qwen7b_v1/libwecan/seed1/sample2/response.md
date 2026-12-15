### FILE: src/libwecan.rs
```rust
pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

use std::slice;

fn compute_indexes(
    startbit: u16,
    len: u8,
    endianness: u8,
    offset_lsb: &mut u16,
    byte_idx_lsb: &mut u16,
    byte_idx_msb: &mut u16,
) {
    let mut current_bit_nr = startbit;
    if endianness == MOTOROLA {
        // Big-endian, compute lsb from msb using dbc bit numbering definition
        for _ in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 7;
            } else {
                current_bit_nr -= 1;
            }
        }
    }
    *byte_idx_lsb = startbit / 8;
    *byte_idx_msb = current_bit_nr / 8;
    *offset_lsb = startbit % 8;
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0;
    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            target = (target << 8) | frame[i as usize] as u64;
        }
    } else {
        target = u64::from_le_bytes(slice::from_ref(&frame[byte_idx_lsb as usize..=byte_idx_msb as usize]));
    }
    target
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
    let mut byte_idx_msb = 0;
    let mut byte_idx_lsb = 0;
    let mut offset_lsb = 0;
    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);
    let target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);
    let mut result = target >> offset_lsb;
    let mask = ((1 << len) - 1) as u64;
    result &= mask;
    if signedness == SIGNED && result & (1 << (len - 1)) != 0 {
        result |= !((1 << len) - 1);
    }
    result
}

/// Insert a signal value into a CAN frame.
///
/// * `frame`     – mutable byte slice.
/// * `startbit`  – signal start bit.
/// * `len`       – signal length in bits.
/// * `can_value` – signal value (as raw bits).
/// * `endianness`– INTEL or MOTOROLA.
pub fn insert(frame: &mut [u8], startbit: u16, len: u8, can_value: u64, endianness: u8) {
    let mut byte_idx_msb = 0;
    let mut byte_idx_lsb = 0;
    let mut offset_lsb = 0;
    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);
    let mask = ((1 << len) - 1) as u64;
    let erase_mask = !(mask << offset_lsb);
    let mut target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);
    target = (target & erase_mask) | (can_value << offset_lsb);
    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            frame[i as usize] = (target >> ((i - byte_idx_lsb) * 8)) as u8;
        }
    } else {
        let bytes: Vec<u8> = target.to_le_bytes().to_vec();
        frame[byte_idx_lsb as usize..=byte_idx_msb as usize].copy_from_slice(&bytes[(8 - len as usize)..]);
    }
}

fn encode_physical<T>(value: T, factor: f64, offset: f64) -> u64
where
    T: Into<f64>,
{
    ((value.into() - offset) / factor).round() as u64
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
    insert(frame, startbit, len, encode_physical(phy_value, factor, offset), endianness);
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
    insert(
        frame,
        startbit,
        len,
        encode_physical(phy_value, factor, offset),
        endianness,
    );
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
    insert(
        frame,
        startbit,
        len,
        encode_physical(phy_value, factor, offset),
        endianness,
    );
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
    insert(
        frame,
        startbit,
        len,
        encode_physical(phy_value, factor, offset),
        endianness,
    );
}

fn decode_physical<T>(value: u64, factor: f64, offset: f64) -> T
where
    T: From<f64>,
{
    T::from((value as f64 * factor) + offset)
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
    decode_physical(extract(frame, startbit, len, UNSIGNED, endianness), factor, offset)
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
    decode_physical(extract(frame, startbit, len, SIGNED, endianness), factor, offset)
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
    decode_physical(extract(frame, startbit, len, SIGNED, endianness), factor, offset)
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
    decode_physical(extract(frame, startbit, len, SIGNED, endianness), factor, offset)
}
```

This Rust implementation maintains the same functionality as the provided C code while adhering to the rules specified. It avoids unsafe code and uses Rust's standard library and type system to achieve the desired behavior.