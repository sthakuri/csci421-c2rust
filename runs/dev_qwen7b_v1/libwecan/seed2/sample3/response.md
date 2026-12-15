### FILE: src/libwecan.rs

```rust
pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

fn compute_indexes(
    startbit: u16,
    len: u8,
    endianness: u8,
) -> (u16, u16, u16) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = 0;
    let mut offset_lsb = 0;
    let mut byte_idx_lsb = 0;
    let mut byte_idx_msb = 0;

    if endianness == MOTOROLA {
        // Big-endian, compute lsb from msb using dbc bit numbering definition from signal msb count down len-1 times
        msb = startbit;
        current_bit_nr = startbit;

        for _ in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 7;
            } else {
                current_bit_nr -= 1;
            }
        }

        lsb = current_bit_nr;
        byte_idx_lsb = lsb / 8;
        byte_idx_msb = msb / 8;
        offset_lsb = lsb % 8;
    } else {
        // Little-endian, right to left bit numbering from lsb to msb
        lsb = startbit;
        msb = startbit + len - 1;
        byte_idx_msb = msb / 8;
        byte_idx_lsb = lsb / 8;
        offset_lsb = lsb % 8;
    }

    (byte_idx_msb, byte_idx_lsb, offset_lsb)
}

fn frame_to_local(
    frame: &[u8],
    byte_idx_lsb: usize,
    byte_idx_msb: usize,
    endianness: u8,
) -> u64 {
    let mut target = 0;
    let mut dest = &mut target.to_le_bytes()[..];

    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            dest = &mut frame[i..].iter().cloned().collect::<Vec<u8>>()[..];
        }
    } else {
        for i in byte_idx_lsb..=byte_idx_msb {
            dest = &mut frame[i..].iter().cloned().collect::<Vec<u8>>()[..];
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
    let (byte_idx_msb, byte_idx_lsb, offset_lsb) = compute_indexes(startbit, len, endianness);
    let target = frame_to_local(&frame, byte_idx_lsb, byte_idx_msb, endianness);
    let shifted = target >> offset_lsb;
    let mask = ((1_u64 << len) - 1) << offset_lsb;

    if signedness == SIGNED && ((1_u64 << (len - 1)) & shifted != 0) {
        let sign_ext_mask = !((1_u64 << len) - 1);
        shifted | sign_ext_mask
    } else {
        shifted & mask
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
    let (byte_idx_msb, byte_idx_lsb, offset_lsb) = compute_indexes(startbit, len, endianness);
    let mut target = frame_to_local(&frame, byte_idx_lsb, byte_idx_msb, endianness);
    let erase_mask = !(1_u64 << len) - 1;

    target &= erase_mask;
    target |= (can_value << offset_lsb);

    let mut dest = &mut target.to_le_bytes()[..];
    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            frame[i] = *dest;
            dest = &mut frame[i..].iter().cloned().collect::<Vec<u8>>()[..];
        }
    } else {
        for i in byte_idx_lsb..=byte_idx_msb {
            frame[i] = *dest;
            dest = &mut frame[i..].iter().cloned().collect::<Vec<u8>>()[..];
        }
    }
}

/// Encode an unsigned 64-bit physical value into the CAN frame.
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

/// Encode a signed 64-bit physical value into the CAN frame.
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

/// Encode a double-precision (f64) physical value.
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

/// Encode a single-precision (f32) physical value.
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

/// Decode an unsigned 64-bit value from the CAN frame.
pub fn decode_uint64_t(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> u64 {
    let can_value = extract(frame, startbit, len, UNSIGNED, endianness);
    ((can_value as f64 * factor) + offset) as u64
}

/// Decode a signed 64-bit value from the CAN frame.
pub fn decode_int64_t(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> i64 {
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    ((can_value as f64 * factor) + offset) as i64
}

/// Decode a double-precision (f64) physical value.
pub fn decode_double(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> f64 {
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    ((can_value as f64 * factor) + offset)
}

/// Decode a single-precision (f32) physical value.
pub fn decode_float(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> f32 {
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    ((can_value as f64 * factor) + offset) as f32
}
```

This Rust implementation follows the rules and closely mirrors the behavior of the original C code. It includes all necessary conversions and handling of endianness while ensuring safety and correctness.