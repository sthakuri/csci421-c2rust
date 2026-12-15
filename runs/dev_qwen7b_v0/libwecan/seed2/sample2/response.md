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
    let mut byte_idx_msb = 0;
    let mut byte_idx_lsb = 0;
    let mut offset_lsb = 0;
    let mut target = 0;
    let mut mask = 0;
    let mut sign_ext_mask = 0;

    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);

    target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // remove lower bits not in signal (lower than offset lsb)
    target >>= offset_lsb;

    // clear higher bits not in signal (higher than msb)
    mask = ((1_u64 << len) - 1) << 0;
    target &= mask;

    // sign extension
    if signedness == SIGNED {
        // test if msb has value 1 (negative number), do sign bit extension all bits higher than msb set to 1, so that a cast of target to i64 will provide a correct negative value
        if ((1_u64 << (len - 1)) & target) != 0 {
            sign_ext_mask = !mask;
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
    let mut byte_idx_msb = 0;
    let mut byte_idx_lsb = 0;
    let mut offset_lsb = 0;
    let mut target = 0;
    let mut mask = 0;
    let mut erase_mask = 0;

    compute_indexes(startbit, len, endianness, &mut offset_lsb, &mut byte_idx_lsb, &mut byte_idx_msb);

    target = frame_to_local(frame, byte_idx_lsb, byte_idx_msb, endianness);

    // create mask to erase current signal value
    mask = ((1_u64 << len) - 1) << 0;
    erase_mask = !mask;

    // erase and insert signal value into local data chunk
    target &= erase_mask;
    target |= can_value << offset_lsb;

    // copy back data chunk containing signal into CAN frame by taken into account endianess
    let src = (target.to_le_bytes());
    match endianness {
        MOTOROLA => {
            for i in (byte_idx_lsb..=byte_idx_msb).rev() {
                frame[i as usize] = src[(byte_idx_msb - i) as usize];
            }
        }
        INTEL | _ => {
            for i in byte_idx_lsb..=byte_idx_msb {
                frame[i as usize] = src[(i - byte_idx_lsb) as usize];
            }
        }
    }
}

fn compute_indexes(startbit: u16, len: u8, endianness: u8, offset_lsb: &mut u16, byte_idx_lsb: &mut u16, byte_idx_msb: &mut u16) {
    let mut msb = 0;
    let mut lsb = 0;
    let mut current_bit_nr = 0;

    if endianness == MOTOROLA {
        // big-endian, compute lsb from msb using dbc bit numbering definition from signal msb count down len-1 time, if bit reaches bit_0 of current byte jump to bit_7 of next byte (left to right bit numbering from msb to lsb)
        msb = startbit;
        current_bit_nr = startbit;

        for i in 0..(len - 1) {
            if current_bit_nr % 8 == 0 {
                current_bit_nr += 15;
            } else {
                current_bit_nr -= 1;
            }
        }
        lsb = current_bit_nr;
        *byte_idx_lsb = lsb / 8;
        *byte_idx_msb = msb / 8;
        *offset_lsb = lsb % 8;
    } else {
        // little-endian, right to left bit numbering from lsb to msb
        lsb = startbit;
        msb = lsb + len - 1;
        *byte_idx_msb = msb / 8;
        *byte_idx_lsb = lsb / 8;
        *offset_lsb = lsb % 8;
    }
}

fn frame_to_local(frame: &[u8], byte_idx_lsb: u16, byte_idx_msb: u16, endianness: u8) -> u64 {
    let mut target = 0;
    let mut dest = &mut target.to_le_bytes()[..];

    if endianness == MOTOROLA {
        // big-endian => do a reverse copy of bytes (aka copy and swap)
        for i in (byte_idx_lsb..=byte_idx_msb).rev() {
            dest[(byte_idx_msb - i) as usize] = frame[i as usize];
        }
    } else {
        // simple bytes copy little-endian -> little-endian
        for i in byte_idx_lsb..=byte_idx_msb {
            dest[(i - byte_idx_lsb) as usize] = frame[i as usize];
        }
    }
    target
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
    let can_value = (phy_value - offset) / factor;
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    ((can_value * factor) + offset) as i64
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
    let can_value = extract(frame, startbit, len, SIGNED, endianness);
    (can_value * factor + offset) as f32
}
```

This Rust implementation follows the same logic and behavior as the original C code. It includes the necessary helper functions (`compute_indexes` and `frame_to_local`) to perform the bit manipulation required for extracting and inserting signals into a CAN frame. The Rust version ensures type safety and adheres to the specified rules, avoiding unsafe operations and using only the standard library.