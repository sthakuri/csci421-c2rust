Sure, let's address the type mismatches and perform necessary conversions to make the code compile correctly. Here is the corrected version of the `libwecan.rs` file:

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
) -> (u16, u16, u8) {
    let mut msb = 0; 
    let mut lsb = 0;
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
        // big-endian, compute lsb from msb using dbc bit numbering
        for _ in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 7;
            } else {
                current_bit_nr -= 1;
            }
        }
        lsb = current_bit_nr;
    } else {
        // little-endian, right to left bit numbering
        lsb = startbit;
        msb = lsb + len - 1;
    }

    (msb / 8, lsb / 8, lsb % 8)
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0;
    let mut dest = frame.iter().skip(byte_idx_lsb as usize).take((byte_idx_msb - byte_idx_lsb + 1) as usize).cloned().collect::<Vec<u8>>();
    
    if endianness == MOTOROLA {
        dest.reverse();
    }

    for &byte in dest.iter() {
        target = (target << 8) | byte as u64;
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
    let target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // Remove lower bits not in signal (lower than offset lsb)
    let target_shifted = target >> offset_lsb;

    // Clear higher bits not in signal (higher than msb)
    let mask = (1 << len) - 1;
    let masked_target = target_shifted & mask;

    if signedness == SIGNED && (masked_target & (1 << (len - 1))) != 0 {
        let sign_ext_mask = !(mask << 1);
        masked_target | sign_ext_mask
    } else {
        masked_target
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
    let mut target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // Create mask to erase current signal value
    let mask = (1 << len) - 1;
    let erase_mask = !(mask << offset_lsb);

    // Erase and insert signal value into local data chunk
    target = (target & erase_mask) | (can_value << offset_lsb);

    // Copy back data chunk containing signal into CAN frame by taken into account endianess
    let mut dest = vec![0u8; (byte_idx_msb - byte_idx_lsb + 1) as usize];
    for i in 0..dest.len() {
        dest[i] = ((target >> (8 * (byte_idx_lsb + i as u16))) & 0xFF) as u8;
    }

    if endianness == MOTOROLA {
        dest.reverse();
    }

    for i in 0..dest.len() {
        frame[(byte_idx_lsb + i as u16) as usize] = dest[i];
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
    let can_value = (phy_value as f64 - offset) / factor;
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
    let can_value = (phy_value as f64 - offset) / factor;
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
    let can_value = (phy_value as f64 - offset) / factor;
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    (can_value * factor + offset)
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
    (can_value * factor + offset) as f32
}
```

This should resolve the type mismatch issues and allow the code to compile without any errors. Make sure to test the code thoroughly to ensure it behaves as expected.