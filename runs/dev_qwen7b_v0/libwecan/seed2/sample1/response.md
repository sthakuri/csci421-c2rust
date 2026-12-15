### FILE: src/libwecan.rs

```rust
pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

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
    let mut result = 0;
    let (mut byte_idx_lsb, mut byte_idx_msb, mut offset_lsb) = compute_indexes(startbit, len, endianness);

    // Copy the relevant bytes to a temporary buffer
    let mut temp_buffer = 0;
    if endianness == MOTOROLA {
        // Big-endian: reverse order copy (copy and swap)
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            temp_buffer |= (frame[i] as u64) << (8 * (byte_idx_lsb - i));
        }
    } else {
        // Little-endian, simple bytes copy
        for i in byte_idx_lsb..=byte_idx_msb {
            temp_buffer |= (frame[i] as u64) << (8 * (i - byte_idx_lsb));
        }
    }

    // Remove lower bits not in signal (lower than offset_lsb)
    temp_buffer >>= offset_lsb;

    // Clear higher bits not in signal (higher than msb)
    let mask = ((1_u64 << len) - 1) << offset_lsb;
    result = temp_buffer & mask;

    // Sign extension
    if signedness == SIGNED && result & (1_u64 << (len - 1)) != 0 {
        let sign_ext_mask = !((1_u64 << len) - 1);
        result |= sign_ext_mask;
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
    let (mut byte_idx_lsb, mut byte_idx_msb, mut offset_lsb) = compute_indexes(startbit, len, endianness);

    // Create a mask to erase current signal value
    let mask = ((1_u64 << len) - 1) << offset_lsb;
    let erase_mask = !mask;

    // Erase and insert signal value into local data chunk
    let mut temp_buffer = extract(frame, startbit, len, UNSIGNED, endianness);
    temp_buffer &= erase_mask;
    temp_buffer |= can_value << offset_lsb;

    // Copy back data chunk containing signal into CAN frame by taking into account endianess
    if endianness == MOTOROLA {
        // Big-endian, reverse order copy (copy and swap)
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            frame[i] = ((temp_buffer >> (8 * (byte_idx_lsb - i))) & 0xFF) as u8;
        }
    } else {
        // Little-endian, simple bytes copy
        for i in byte_idx_lsb..=byte_idx_msb {
            frame[i] = ((temp_buffer >> (8 * (i - byte_idx_lsb))) & 0xFF) as u8;
        }
    }
}

/// Compute byte indexes of msb, lsb and lsb bit offset from signal parameters.
fn compute_indexes(startbit: u16, len: u8, endianness: u8) -> (u16, u16, u16) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
        // Big-endian, compute lsb from msb using dbc bit numbering definition
        msb = startbit;
        for _ in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 15;
            } else {
                current_bit_nr -= 1;
            }
        }
        lsb = current_bit_nr;
    } else {
        // Little-endian, right to left bit numbering from lsb to msb
        lsb = startbit;
        msb = startbit + len - 1;
    }

    (lsb, msb, lsb % 8)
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
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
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
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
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
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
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
    let can_value = ((phy_value - offset) / factor) as u64;
    insert(frame, startbit, len, can_value, endianness);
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
    (can_value * factor + offset) as u64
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness) as i64;
    (can_value * factor + offset) as i64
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness) as i64;
    (can_value * factor + offset) as f64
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness) as i64;
    (can_value * factor + offset) as f32
}
```