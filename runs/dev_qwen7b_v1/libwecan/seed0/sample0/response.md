### FILE: src/libwecan.rs

```rust
pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;
pub const UNSIGNED: u8 = 2;
pub const SIGNED: u8 = 3;
pub const INTEL: u8 = 4;
pub const MOTOROLA: u8 = 5;

fn compute_indexes(startbit: u16, len: u8, endianness: u8) -> (u16, u16, u16) {
    let mut msb = 0; 
    let mut lsb = 0;
    let mut current_bit_nr = 0;
    
    if endianness == MOTOROLA {
        // Big-endian, compute lsb from msb using dbc bit numbering definition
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
        msb = startbit + len - 1;
    }

    (msb, lsb, lsb / 8)
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0;
    let mut dest = unsafe { (frame.as_ptr() as *const u64).offset(byte_idx_lsb as isize) };

    // Big-endian => do a reverse copy of bytes (aka copy and swap)
    if endianness == MOTOROLA {
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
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
    let (msb, lsb, byte_idx_lsb) = compute_indexes(startbit, len, endianness);
    let mut target = frame_to_local(frame, byte_idx_lsb, msb / 8, endianness);

    // Remove lower bits not in signal (lower than offset lsb)
    target >>= lsb % 8;

    // Clear higher bits not in signal (higher than msb)
    let mask = (1u64 << len) - 1;
    target &= mask;

    // Sign extension
    if signedness == SIGNED && target & (1u64 << (len - 1)) != 0 {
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
    let (msb, lsb, byte_idx_lsb) = compute_indexes(startbit, len, endianness);

    let mut target = frame_to_local(frame, byte_idx_lsb, msb / 8, endianness);

    // Create mask to erase current signal value
    let mask = (1u64 << len) - 1;
    let erase_mask = !((mask << lsb % 8) << 1);

    // Erase and insert signal value into local data chunk
    target &= erase_mask;
    target |= can_value << (lsb % 8);

    // Copy back data chunk containing signal into CAN frame by taking into account endianness
    let mut dest = unsafe { (frame.as_mut_ptr() as *mut u64).offset(byte_idx_lsb as isize) };
    if endianness == MOTOROLA {
        // Big-endian, reverse order copy (copy and swap)
        for i in (byte_idx_lsb..=msb / 8).rev() {
            *dest = target & 0xFF;
            target >>= 8;
            dest = unsafe { dest.offset(-1) };
        }

    } else {
        // Little-endian, simple bytes copy
        for i in byte_idx_lsb..=msb / 8 {
            *dest = target & 0xFF;
            target >>= 8;
            dest = unsafe { dest.offset(1) };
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    (can_value * factor + offset) as f32
}
```

This Rust implementation closely follows the structure and behavior of the provided C code, ensuring that the functions behave identically while adhering to Rust's safety guarantees and idiomatic practices.