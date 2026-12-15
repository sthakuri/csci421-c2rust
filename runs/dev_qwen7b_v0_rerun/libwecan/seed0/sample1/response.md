### FILE: src/libwecan.rs
```rust
pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

use std::convert::TryInto;

fn compute_indexes(startbit: u16, len: u8, endianness: u8) -> (u16, u16, u16) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = startbit;

    if endianness == MOTOROLA {
        // big-endian, compute lsb from msb using dbc bit numbering definition from signal msb count down len-1 time, if bit reaches bit_0 of current byte jump to bit_7 of next byte (left to right bit numbering from msb to lsb)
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
        msb = startbit + len - 1;
    }

    (msb, lsb, lsb % 8)
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0u64;
    let mut dest = &mut target.to_le_bytes()[..];

    // big-endian => do a reverse copy of bytes (aka copy and swap)
    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            dest[byte_idx_msb as usize - i as usize] = frame[i as usize];
        }
    } else {
        // simple bytes copy little-endian -> little-endian
        for i in byte_idx_lsb..=byte_idx_msb {
            dest[byte_idx_lsb as usize - i as usize] = frame[i as usize];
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
/// Returns a u64 value (if the signal is signed, it is already sign-extended).
pub fn extract(frame: &[u8], startbit: u16, len: u8, signedness: u8, endianness: u8) -> u64 {
    let (msb, lsb, offset_lsb) = compute_indexes(startbit, len, endianness);

    let target = frame_to_local(frame, lsb, msb, endianness);

    // remove lower bits not in signal (lower than offset_lsb)
    let target = target >> offset_lsb;

    // clear higher bits not in signal (higher than msb)
    let mask = (1u64 << len) - 1;
    let target = target & mask;

    // sign extension
    if signedness == SIGNED && (1 << (len - 1)) & target != 0 {
        let sign_ext_mask = !(mask << 1);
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
    let (msb, lsb, offset_lsb) = compute_indexes(startbit, len, endianness);

    let mut target = frame_to_local(frame, lsb, msb, endianness);

    // create mask to erase current signal value
    let mask = (1u64 << len) - 1;
    let erase_mask = !(mask << offset_lsb);

    // erase and insert signal value into local data chunk
    target = (target & erase_mask) | (can_value << offset_lsb);

    // copy back data chunk containing signal into CAN frame by taking into account endianness
    let target_bytes = target.to_le_bytes();
    let dest = &mut frame[lfb as usize..=mbf as usize];
    if endianness == MOTOROLA {
        // big-endian, reverse order copy (copy and swap)
        for i in (lfb..=mbf).rev() {
            dest[mbf as usize - i as usize] = target_bytes[lfb as usize - i as usize];
        }
    } else {
        // little-endian, simple bytes copy
        for i in lfb..=mbf {
            dest[lfb as usize - i as usize] = target_bytes[lfb as usize - i as usize];
        }
    }
}

fn encode_physical<T: TryInto<u64>>(frame: &mut [u8], phy_value: T, startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) where
    T::Error: Into<()>,
{
    let can_value = ((phy_value.try_into().unwrap() - offset) / factor).round() as u64;
    insert(frame, startbit, len, can_value, endianness);
}

/// Encode an unsigned 64-bit physical value into the CAN frame.
pub fn encode_uint64_t(frame: &mut [u8], phy_value: u64, startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) {
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
}

/// Encode a signed 64-bit physical value into the CAN frame.
pub fn encode_int64_t(frame: &mut [u8], phy_value: i64, startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) {
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
}

/// Encode a double-precision (f64) physical value.
pub fn encode_double(frame: &mut [u8], phy_value: f64, startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) {
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
}

/// Encode a single-precision (f32) physical value.
pub fn encode_float(frame: &mut [u8], phy_value: f32, startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) {
    encode_physical(frame, phy_value, startbit, len, endianness, factor, offset);
}

fn decode_physical<T>(frame: &[u8], startbit: u16, len: u8, signedness: u8, endianness: u8, factor: f64, offset: f64) -> T
where
    T: From<u64> + From<i64> + From<f64> + From<f32>,
{
    let can_value = extract(frame, startbit, len, signedness, endianness);
    (can_value * factor + offset).try_into().unwrap()
}

/// Decode an unsigned 64-bit value from the CAN frame.
pub fn decode_uint64_t(frame: &[u8], startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) -> u64 {
    decode_physical(frame, startbit, len, UNSIGNED, endianness, factor, offset)
}

/// Decode a signed 64-bit value from the CAN frame.
pub fn decode_int64_t(frame: &[u8], startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) -> i64 {
    decode_physical(frame, startbit, len, SIGNED, endianness, factor, offset)
}

/// Decode a double-precision (f64) physical value.
pub fn decode_double(frame: &[u8], startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) -> f64 {
    decode_physical(frame, startbit, len, SIGNED, endianness, factor, offset)
}

/// Decode a single-precision (f32) physical value.
pub fn decode_float(frame: &[u8], startbit: u16, len: u8, endianness: u8, factor: f64, offset: f64) -> f32 {
    decode_physical(frame, startbit, len, SIGNED, endianness, factor, offset)
}
```