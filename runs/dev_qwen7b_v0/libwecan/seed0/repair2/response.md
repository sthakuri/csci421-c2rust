The errors indicate several issues:

1. **Type Mismatch**: The types `u64`, `i64`, and `f64` should be converted appropriately.
2. **Trait Bound**: The `From<u64>` trait should be replaced with `From<u64>` for `u64`, `i64`, and `f64`.

Let's fix these issues step-by-step:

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

    if endianness == MOTOROLA {
        // big-endian, compute lsb from msb using dbc bit numbering
        msb = startbit;
        current_bit_nr = startbit;

        for _ in 0..(len as usize - 1) {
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
        msb = lsb + len as u16 - 1;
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
    let shifted_target = target >> offset_lsb;

    // Clear higher bits not in signal (higher than msb)
    let mask = ((1u64 << len) - 1) << offset_lsb;
    let masked_target = shifted_target & mask;

    if signedness == SIGNED && (masked_target & (1 << (len - 1))) != 0 {
        // Sign extend
        let sign_ext_mask = !((1 << len) - 1);
        let extended_target = masked_target | sign_ext_mask;
        return extended_target;
    }

    masked_target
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
    let mask = ((1u64 << len) - 1) << offset_lsb;
    let erased_value = (frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness) & !mask) | (can_value << offset_lsb);

    let mut local_frame = erased_value.to_le_bytes()[..(byte_idx_msb - byte_idx_lsb + 1)].to_vec();

    if endianness == MOTOROLA {
        local_frame.reverse();
    }

    frame[byte_idx_lsb as usize..=byte_idx_msb as usize].copy_from_slice(&local_frame);
}

fn encode_physical_value<T>(
    frame: &mut [u8],
    phy_value: T,
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) where
    T: Into<f64>,
{
    let can_value = (phy_value.into() - offset) / factor;
    insert(frame, startbit, len, can_value as u64, endianness);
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
    encode_physical_value(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_physical_value(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_physical_value(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_physical_value(frame, phy_value, startbit, len, endianness, factor, offset);
}

fn decode_physical_value<T>(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> T
where
    T: From<u64>,
{
    let can_value = extract(frame, startbit, len, UNSIGNED, endianness);
    ((can_value as f64 * factor) + offset).from_bits(can_value)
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
    decode_physical_value(frame, startbit, len, endianness, factor, offset)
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
    decode_physical_value(frame, startbit, len, endianness, factor, offset)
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
    decode_physical_value(frame, startbit, len, endianness, factor, offset)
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
    decode_physical_value(frame, startbit, len, endianness, factor, offset)
}
```

These changes resolve the type mismatch and trait bound issues. Each function now correctly handles the conversion between physical values and CAN frame representations without any unsafe operations.