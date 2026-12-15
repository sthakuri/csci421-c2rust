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
    let mut offset_lsb = 0;
    let mut byte_idx_lsb = 0;
    let mut byte_idx_msb = 0;

    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);

    let mut target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // Remove lower bits not in signal (lower than offset lsb)
    target >>= offset_lsb;

    // Clear higher bits not in signal (higher than msb)
    let mask = ((1u64 << len) - 1);
    target &= mask;

    // Sign extension
    if signedness == SIGNED {
        if ((1u64 << (len - 1)) & target) != 0 {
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
    let mut offset_lsb = 0;
    let mut byte_idx_lsb = 0;
    let mut byte_idx_msb = 0;

    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);

    let mut target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // Create mask to erase current signal value
    let mask = ((1u64 << len) - 1);
    let erase_mask = !(mask << offset_lsb);

    // Erase and insert signal value into local data chunk
    target = (target & erase_mask) | (can_value << offset_lsb);

    // Copy back data chunk containing signal into CAN frame by taking into account endianness
    let mut src = target.to_le_bytes();
    if endianness == MOTOROLA {
        // Big-endian, reverse order copy (copy and swap)
        for i in byte_idx_lsb..=byte_idx_msb {
            frame[(byte_idx_msb - i + byte_idx_lsb) as usize] = src[(i - byte_idx_lsb) as usize];
        }
    } else {
        // Little-endian, simple bytes copy
        for i in byte_idx_lsb..=byte_idx_msb {
            frame[i as usize] = src[(i - byte_idx_lsb) as usize];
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
    let can_value = ((phy_value as f64) - offset) / factor;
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
    (can_value as f64 * factor + offset) as u64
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
    (can_value as f64 * factor + offset) as i64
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
    (can_value as f64 * factor + offset)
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
    (can_value as f64 * factor + offset) as f32
}

// Helper function to compute the indexes
fn compute_indexes(
    startbit: u16,
    len: u8,
    endianness: u8,
    offset_lsb: &mut u16,
    byte_idx_lsb: &mut u16,
    byte_idx_msb: &mut u16,
) {
    if endianness == MOTOROLA {
        // Big-endian, compute lsb from msb using dbc bit numbering definition
        // from signal msb count down len-1 time, if bit reaches bit_0 of current byte jump to bit_7 of next byte
        let mut msb = startbit;
        let mut current_bit_nr = startbit;

        for _ in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 15;
            } else {
                current_bit_nr -= 1;
            }
        }
        let lsb = current_bit_nr;
        *byte_idx_lsb = lsb / 8;
        *byte_idx_msb = msb / 8;
        *offset_lsb = lsb % 8;
    } else {
        // Little-endian, right to left bit numbering from lsb to msb
        let lsb = startbit;
        let msb = lsb + len - 1;
        *byte_idx_msb = msb / 8;
        *byte_idx_lsb = lsb / 8;
        *offset_lsb = lsb % 8;
    }
}

// Helper function to copy 8 bytes data chunk containing signal to a local temp var
fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = frame[byte_idx_lsb as usize] as u64;

    if endianness == MOTOROLA {
        // Big-endian => do a reverse copy of bytes (aka copy and swap)
        for i in (byte_idx_msb..byte_idx_lsb).rev() {
            target <<= 8;
            target |= frame[i as usize] as u64;
        }
    } else {
        // Simple bytes copy little-endian -> little-endian
        for i in byte_idx_lsb + 1..=byte_idx_msb {
            target <<= 8;
            target |= frame[i as usize] as u64;
        }
    }
    target
}
```

This Rust translation maintains the behavior and structure of the original C code while adhering to Rust's safety and idioms. All functions are implemented without using `unsafe`, and the logic closely follows the C code's operations.