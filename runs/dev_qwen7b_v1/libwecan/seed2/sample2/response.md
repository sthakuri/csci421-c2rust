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
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
        // big-endian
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
        // little-endian
        lsb = startbit;
        msb = lsb + len - 1;
    }

    (msb, lsb, lsb / 8)
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0;
    let mut dest = &mut target.to_le_bytes()[..];

    if endianness == MOTOROLA {
        // big-endian
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            dest[0] = frame[i as usize];
            dest = &mut dest[1..];
        }
    } else {
        // little-endian
        for i in byte_idx_lsb..=byte_idx_msb {
            dest[0] = frame[i as usize];
            dest = &mut dest[1..];
        }
    }

    target.from_le_bytes()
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
    let offset_lsb = lsb % 8;

    let mut shifted_target = target >> offset_lsb;
    let mask = ((1u64 << len) - 1) << offset_lsb;

    shifted_target &= mask;

    if signedness == SIGNED && ((1 << (len - 1)) & shifted_target != 0) {
        let sign_ext_mask = !((1 << len) - 1);
        shifted_target |= sign_ext_mask;
    }

    shifted_target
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
    let offset_lsb = lsb % 8;
    let mask = ((1u64 << len) - 1) << offset_lsb;
    let erase_mask = !mask;

    let mut target = frame_to_local(frame, byte_idx_lsb, msb, endianness);
    target &= erase_mask;
    target |= (can_value << offset_lsb);

    let mut dest = &mut target.to_le_bytes()[..];
    if endianness == MOTOROLA {
        // big-endian
        for i in (byte_idx_lsb..=msb).rev() {
            frame[i as usize] = dest[0];
            dest = &mut dest[1..];
        }
    } else {
        // little-endian
        for i in byte_idx_lsb..=msb {
            frame[i as usize] = dest[0];
            dest = &mut dest[1..];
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
    let can_value = ((phy_value as f64) - offset) / factor;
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
    let can_value = ((phy_value - offset) / factor) as i64;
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
    let can_value = ((phy_value as f64) - offset) / factor;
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness) as i64;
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness) as i64;
    (can_value * factor + offset)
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness) as i64;
    (can_value * factor + offset) as f32
}
```