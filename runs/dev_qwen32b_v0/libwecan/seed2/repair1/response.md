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
    let (offset_lsb, byte_idx_lsb, byte_idx_msb) = compute_indexes(startbit, len, endianness);
    let mut target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // Remove lower bits not in signal (lower than offset lsb)
    target >>= offset_lsb;

    // Clear higher bits not in signal (higher than msb)
    let mask = ((1_u64 << len) - 1);
    target &= mask;

    // Sign extension
    if signedness == SIGNED {
        if (1_u64 << (len - 1)) & target != 0 {
            let sign_ext_mask = !mask;
            target |= sign_ext_mask;
        }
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
    let (offset_lsb, byte_idx_lsb, byte_idx_msb) = compute_indexes(startbit, len, endianness);
    let mut target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // Create mask to erase current signal value
    let mask = ((1_u64 << len) - 1);
    let erase_mask = !(mask << offset_lsb);

    // Erase and insert signal value into local data chunk
    target = (target & erase_mask) | (can_value << offset_lsb);

    // Copy back data chunk containing signal into CAN frame by taking into account endianness
    let bytes = target.to_le_bytes();
    if endianness == MOTOROLA {
        // Big-endian, reverse order copy (copy and swap)
        for i in byte_idx_msb..=byte_idx_lsb {
            frame[i as usize] = bytes[(byte_idx_lsb - i) as usize];
        }
    } else {
        // Little-endian, simple bytes copy
        for i in byte_idx_lsb..=byte_idx_msb {
            frame[i as usize] = bytes[(i - byte_idx_lsb) as usize];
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
    let can_value = ((phy_value as f64 - offset) / factor) as u64;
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
    let can_value = ((phy_value as f64 - offset) / factor) as u64;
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
    let can_value = ((phy_value as f64 - offset) / factor) as u64;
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
    ((can_value as f64) * factor + offset) as u64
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
    ((can_value as f64) * factor + offset) as i64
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
    (can_value as f64) * factor + offset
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
    ((can_value as f64) * factor + offset) as f32
}

// Helper function to compute byte indexes
fn compute_indexes(startbit: u16, len: u8, endianness: u8) -> (u16, u16, u16) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = 0;

    if endianness == MOTOROLA {
        // Big-endian, compute lsb from msb using dbc bit numbering definition from signal msb count down len-1 time, if bit reaches bit_0 of current byte jump to bit_7 of next byte (left to right bit numbering from msb to lsb)
        msb = startbit;
        current_bit_nr = startbit;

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
        msb = lsb + u16::from(len) - 1;
    }

    let byte_idx_lsb = lsb / 8;
    let byte_idx_msb = msb / 8;
    let offset_lsb = lsb % 8;

    (offset_lsb, byte_idx_lsb, byte_idx_msb)
}

// Helper function to copy 8 bytes data chunk containing signal to a local temp var
fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0_u64;

    if endianness == MOTOROLA {
        // Big-endian => do a reverse copy of bytes (aka copy and swap)
        for i in (byte_idx_msb..=byte_idx_lsb).rev() {
            target <<= 8;
            target |= frame[i as usize] as u64;
        }
    } else {
        // Simple bytes copy little-endian -> little-endian
        for i in byte_idx_lsb..=byte_idx_msb {
            target <<= 8;
            target |= frame[i as usize] as u64;
        }
    }

    target
}
```

The issue was that the subtraction `lsb + len - 1` caused a type mismatch because `lsb` is of type `u16` and `len` is of type `u8`. To fix this, I converted `len` to `u16` using `u16::from(len)` before performing the arithmetic operation. This ensures that both operands are of the same type (`u16`).