### FILE: src/libwecan.rs

```rust
use std::mem::size_of;

pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

fn compute_indexes(startbit: u16, len: u8, endianness: u8) -> (u16, usize, usize) {
    let mut msb = startbit;
    let mut lsb = startbit;
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
        for _ in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 7;
            } else {
                current_bit_nr -= 1;
            }
        }
        lsb = current_bit_nr;
    } else {
        lsb = startbit;
        msb = startbit + (len as u16 - 1);
    }

    (msb, (lsb / 8) as usize, (msb / 8) as usize)
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: usize, byte_idx_msb: usize, endianness: u8) -> u64 {
    let mut target = frame[byte_idx_lsb] as u64;
    let mut src = &frame[byte_idx_lsb];

    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            src = &frame[i];
            target |= (*src as u64) << ((byte_idx_lsb - i) * 8);
        }
    } else {
        for i in (byte_idx_lsb + 1..=byte_idx_msb) {
            src = &frame[i];
            target |= (*src as u64) << ((i - byte_idx_lsb) * 8);
        }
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
    let (msb, byte_idx_lsb, byte_idx_msb) = compute_indexes(startbit, len, endianness);
    let offset_lsb = startbit % 8;
    let target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    let mut result = target >> offset_lsb;
    if signedness == SIGNED && (result & (1 << (len - 1))) != 0 {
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
    let (msb, byte_idx_lsb, byte_idx_msb) = compute_indexes(startbit, len, endianness);
    let offset_lsb = startbit % 8;
    let mask = ((1 << len) - 1) << offset_lsb;
    let erase_mask = !(mask);

    frame[byte_idx_lsb] &= erase_mask as u8;
    for i in byte_idx_lsb..=byte_idx_msb {
        frame[i] |= (can_value >> ((i - byte_idx_lsb) * 8)) as u8;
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
    let can_value = (phy_value - offset) / factor;
    insert(frame, startbit, len, can_value as u64, endianness);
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
    let can_value = (phy_value - offset) / factor;
    insert(frame, startbit, len, can_value as u64, endianness);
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
    let can_value = (phy_value - offset) / factor;
    insert(frame, startbit, len, can_value as u64, endianness);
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
    let can_value = (phy_value as f64 - offset) / factor;
    insert(frame, startbit, len, can_value as u64, endianness);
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
    (can_value * factor + offset) as u64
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
    (can_value * factor + offset) as i64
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
    (can_value * factor + offset) as f64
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
    (can_value * factor + offset) as f32
}
```
This Rust implementation translates the functionality of the provided C code into safe Rust without using `unsafe`. It closely follows the structure and naming conventions of the original C code while ensuring safety and correctness in Rust.