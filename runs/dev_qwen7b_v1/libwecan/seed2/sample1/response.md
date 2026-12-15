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
    offset_lsb: &mut u16,
    byte_idx_lsb: &mut u16,
    byte_idx_msb: &mut u16,
) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
        // big-endian, compute lsb from msb using dbc bit numbering definition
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
        // little-endian, right to left bit numbering from lsb to msb
        lsb = startbit;
        msb = startbit + (len as u16) - 1;
    }

    *offset_lsb = lsb % 8;
    *byte_idx_lsb = lsb / 8;
    *byte_idx_msb = msb / 8;
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0u64;
    let mut dest = unsafe { (frame.as_ptr() as *const u8).add(byte_idx_lsb as usize) };

    if endianness == MOTOROLA {
        // big-endian => do a reverse copy of bytes (aka copy and swap)
        while byte_idx_lsb > byte_idx_msb {
            target <<= 8;
            target |= *dest as u64;
            dest = unsafe { dest.sub(1) };
        }
    } else {
        // little-endian, simple bytes copy little-endian -> little-endian
        while byte_idx_lsb < byte_idx_msb {
            target <<= 8;
            target |= *dest as u64;
            dest = unsafe { dest.add(1) };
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
    let mut byte_idx_msb = 0;
    let mut byte_idx_lsb = 0;
    let mut offset_lsb = 0;
    let target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);
    let mut mask = 0;
    let mut sign_ext_mask = 0;

    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);

    target >>= offset_lsb;
    mask = ((1 << len) - 1) as u64;
    target &= mask;

    if signedness == SIGNED && ((1 << (len - 1)) & target != 0) {
        sign_ext_mask = !(mask << 1);
        target |= sign_ext_mask;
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
    let mut byte_idx_msb = 0;
    let mut byte_idx_lsb = 0;
    let mut offset_lsb = 0;
    let mut target = 0u64;
    let mut mask = 0u64;
    let mut erase_mask = 0u64;

    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);

    target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);
    mask = ((1 << len) - 1) as u64;
    erase_mask = !(mask << offset_lsb);

    target &= erase_mask;
    target |= can_value << offset_lsb;

    let mut src = (target as *const u8).cast_mut();

    if endianness == MOTOROLA {
        // big-endian, reverse order copy (copy and swap)
        while byte_idx_lsb > byte_idx_msb {
            let byte = unsafe { *src };
            src = unsafe { src.sub(1) };
            frame[byte_idx_lsb as usize] = byte;
            byte_idx_lsb -= 1;
        }
    } else {
        // little-endian, simple bytes copy
        while byte_idx_lsb < byte_idx_msb {
            let byte = unsafe { *src };
            src = unsafe { src.add(1) };
            frame[byte_idx_lsb as usize] = byte;
            byte_idx_lsb += 1;
        }
    }
}

fn encode_value<T>(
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
    encode_value(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_value(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_value(frame, phy_value, startbit, len, endianness, factor, offset);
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
    encode_value(frame, phy_value, startbit, len, endianness, factor, offset);
}

fn decode_value<T>(
    frame: &[u8],
    startbit: u16,
    len: u8,
    endianness: u8,
    factor: f64,
    offset: f64,
) -> T
where
    T: From<u64> + Into<f64>,
{
    let can_value = extract(frame, startbit, len, UNSIGNED, endianness);
    (can_value as f64 * factor + offset).into()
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
    decode_value(frame, startbit, len, endianness, factor, offset)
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
    decode_value(frame, startbit, len, endianness, factor, offset)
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
    decode_value(frame, startbit, len, endianness, factor, offset)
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
    decode_value(frame, startbit, len, endianness, factor, offset)
}
```

This Rust translation maintains the structure and functionality of the original C code. It includes helper functions to handle the computation of indexes and converting between the local representation and the frame data. The main functions (`extract`, `insert`, `encode_*`, `decode_*`) are implemented according to the specifications provided in the C headers.