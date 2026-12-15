### FILE: src/libwecan.rs

```rust
pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

fn compute_indexes(startbit: u16, len: u8, endianness: u8) -> (u16, u16, u16) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = 0;

    if endianness == MOTOROLA {
        msb = startbit;
        current_bit_nr = startbit;

        for _ in 0..len - 1 {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 15;
            } else {
                current_bit_nr -= 1;
            }
        }

        lsb = current_bit_nr;
    } else {
        lsb = startbit;
        msb = lsb + len - 1;
    }

    (msb, lsb, lsb / 8)
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0;
    let mut src = frame.iter().skip(byte_idx_lsb as usize).take((byte_idx_msb - byte_idx_lsb + 1) as usize);

    if endianness == MOTOROLA {
        target = src.next_back().unwrap_or(&0) as u64;
        src.rev().fold(target, |acc, &byte| acc << 8 | byte as u64);
    } else {
        target = src.next().unwrap_or(&0) as u64;
        src.fold(target, |acc, &byte| acc << 8 | byte as u64);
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
    let (msb, lsb, byte_idx_lsb) = compute_indexes(startbit, len, endianness);
    let mut target = frame_to_local(frame, byte_idx_lsb, msb, endianness);

    target >>= lsb;
    let mask = ((1 << len) - 1) as u64;
    target &= mask;

    if signedness == SIGNED && (target & (1 << (len - 1))) != 0 {
        target |= !mask;
    }

    target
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
    let mask = ((1 << len) - 1) as u64;
    let can_value = can_value & mask;

    let mut target = frame_to_local(frame, byte_idx_lsb, msb, endianness);

    target &= !(mask << lsb);
    target |= can_value << lsb;

    if endianness == MOTOROLA {
        let bytes = target.to_le_bytes();
        frame[byte_idx_lsb as usize..=msb as usize].copy_from_slice(bytes.iter().rev());
    } else {
        let bytes = target.to_le_bytes();
        frame[byte_idx_lsb as usize..=msb as usize].copy_from_slice(&bytes);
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
    let can_value = (phy_value - offset) / factor;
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

This Rust implementation follows the interface exactly as specified, translating the behavior of the provided C code into idiomatic Rust. The `compute_indexes` function calculates the necessary indices, `frame_to_local` copies the relevant part of the frame into a local variable, and the main functions (`extract`, `insert`, `encode_*`, `decode_*`) perform the required operations while adhering to the rules and constraints.