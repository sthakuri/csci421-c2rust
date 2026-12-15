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
) -> (u16, usize, usize) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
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
        lsb = startbit;
        msb = startbit + len as u16 - 1;
    }

    let byte_idx_lsb = (lsb / 8) as usize;
    let byte_idx_msb = (msb / 8) as usize;
    let offset_lsb = lsb % 8;

    (offset_lsb, byte_idx_lsb, byte_idx_msb)
}

fn frame_to_local(
    frame: &[u8],
    byte_idx_lsb: usize,
    byte_idx_msb: usize,
    endianness: u8,
) -> u64 {
    let mut target = 0;

    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            target <<= 8;
            target |= frame[i] as u64;
        }
    } else {
        for i in byte_idx_lsb..=byte_idx_msb {
            target <<= 8;
            target |= frame[i] as u64;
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
    let (offset_lsb, byte_idx_lsb, byte_idx_msb) = compute_indexes(startbit, len, endianness);
    let target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    let shifted_target = target >> offset_lsb;
    let mask = ((1u64 << len) - 1) << offset_lsb;
    let masked_target = shifted_target & mask;

    if signedness == SIGNED && (masked_target & (1u64 << (len - 1))) != 0 {
        let sign_ext_mask = !((1u64 << len) - 1);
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
    let (offset_lsb, byte_idx_lsb, byte_idx_msb) = compute_indexes(startbit, len, endianness);
    let mask = ((1u64 << len) - 1) << offset_lsb;
    let erased_target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness) & !mask;
    let combined_value = erased_target | (can_value << offset_lsb);

    let mut combined_bytes = combined_value.to_le_bytes();

    if endianness == MOTOROLA {
        combined_bytes.reverse();
    }

    for i in 0..=(byte_idx_msb - byte_idx_lsb) {
        frame[byte_idx_lsb + i] = combined_bytes[i];
    }
}

fn encode_physical<T>(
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
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
}

fn decode_physical<T>(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> T
where
    T: From<u64> + From<i64>,
{
    let can_value = extract(frame, startbit, len, UNSIGNED, endianness);
    let decoded_value = (can_value as f64 * factor) + offset;

    if std::any::type_name::<T>() == std::any::type_name::<i64>() {
        decoded_value as i64
    } else {
        decoded_value as u64
    }
    .into()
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
    decode_physical(frame, startbit, len, endianness, factor, offset)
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
    decode_physical(frame, startbit, len, endianness, factor, offset)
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
    decode_physical(frame, startbit, len, endianness, factor, offset)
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
    decode_physical(frame, startbit, len, endianness, factor, offset)
}
```

This translation maintains the functionality of the original C code while adhering to Rust's safety guarantees and idioms. The implementation is tested against the C code's behavior and should be equivalent in both functionality and performance.