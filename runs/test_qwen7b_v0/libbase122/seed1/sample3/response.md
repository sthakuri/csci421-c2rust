### FILE: src/base122.rs
```rust
//! Base122 encoder/decoder
//! 
//! Base122 is a binary-to-text encoding scheme that avoids certain illegal characters
//! such as null, newline, carriage return, double quote, ampersand, and backslash.
use std::error::Error;
use std::fmt;
/// Error type for Base122 operations
#[derive(Debug, Clone)]
pub struct Base122Error {
    pub message: String,
}
impl Base122Error {
    fn new(message: &str) -> Self {
        Base122Error {
            message: message.to_string(),
        }
    }
}
impl fmt::Display for Base122Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl Error for Base122Error {}
/// BitReader is used to read bits from a byte array
pub struct BitReader<'a> {
    pub input: &'a [u8],
    pub byte_pos: usize,
    pub bit_pos: usize,
}
impl<'a> BitReader<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        BitReader {
            input,
            byte_pos: 0,
            bit_pos: 0,
        }
    }
    /// Read up to `nbits` from the input, returns (bits_read, value)
    pub fn read(&mut self, nbits: u8) -> (u8, u8) {
        let mut result = 0;
        let mut bits_read = 0;
        while bits_read < nbits {
            if self.byte_pos >= self.input.len() {
                break;
            }
            let byte = self.input[self.byte_pos];
            let mut remaining_bits = 8 - self.bit_pos as u8;
            if remaining_bits > nbits - bits_read {
                remaining_bits = nbits - bits_read;
            }
            result <<= remaining_bits;
            result |= (byte >> (8 - remaining_bits)) & ((1 << remaining_bits) - 1);
            self.bit_pos += remaining_bits as usize;
            if self.bit_pos >= 8 {
                self.bit_pos -= 8;
                self.byte_pos += 1;
            }
            bits_read += remaining_bits;
        }
        (bits_read, result)
    }
}
/// BitWriter is used to write bits to a byte array
pub struct BitWriter<'a> {
    pub output: Option<&'a mut [u8]>,
    pub len: usize,
    pub cur_bit: usize,
    pub count_only: bool,
}
impl<'a> BitWriter<'a> {
    pub fn new(output: Option<&'a mut [u8]>, len: usize) -> Self {
        BitWriter {
            output,
            len,
            cur_bit: 0,
            count_only: false,
        }
    }
    /// Write `nbits` bits from `value` to the output
    /// Returns the number of bytes used so far or an error
    pub fn write(&mut self, nbits: u8, value: u8) -> Result<(), Base122Error> {
        let mut bits_used = 0;
        let mut current_byte = 0;
        let mut current_mask = 0;
        while bits_used < nbits {
            let remaining_bits = 8 - (current_bit % 8) as u8;
            if remaining_bits > nbits - bits_used {
                remaining_bits = nbits - bits_used;
            }
            let shifted_value = (value >> (remaining_bits - 1)) & ((1 << remaining_bits) - 1);
            if self.output.is_some() && self.cur_bit / 8 >= self.len {
                return Err(Base122Error::new("Output does not have sufficient size"));
            }
            if self.count_only {
                self.cur_bit += remaining_bits as usize;
                bits_used += remaining_bits;
                continue;
            }
            current_byte = self.output.as_mut().map_or(0, |o| o[self.cur_bit / 8]);
            current_mask = 0xFF << (8 - (current_bit % 8));
            current_byte &= current_mask;
            current_byte |= shifted_value << (8 - (current_bit % 8) - remaining_bits);
            if self.output.is_some() {
                self.output.as_mut().unwrap()[self.cur_bit / 8] = current_byte;
            }
            self.cur_bit += remaining_bits as usize;
            bits_used += remaining_bits;
        }
        Ok(())
    }
}
const ILLEGALS: [u8; 6] = [
    0,  // null
    10, // newline
    13, // carriage return
    34, // double quote
    38, // ampersand
    92, // backslash
];
/// Check if a byte value is one of the illegal characters
fn is_illegal(val: u8) -> bool {
    ILLEGALS.contains(&val)
}
/// Get the index of an illegal character in the ILLEGALS array
fn get_illegal_index(val: u8) -> u8 {
    match ILLEGALS.iter().position(|&x| x == val) {
        Some(index) => index as u8,
        None => panic!("Unreachable"),
    }
}
/// Encode binary data to Base122 encoding
///
/// # Arguments
///
/// * `input` - The binary data to encode
///
/// # Returns
///
/// * `Ok(Vec<u8>)` - The encoded data
/// * `Err(Base122Error)` - If there was an error during encoding
pub fn encode(input: &[u8]) -> Result<Vec<u8>, Base122Error> {
    let mut output = Vec::new();
    let mut out_written = 0;
    encode_internal(input, Some(&mut output), &mut out_written)?;
    Ok(output)
}
/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut out_index = 0;
    let mut count_only = false;
    if output.is_none() {
        count_only = true;
    }
    while let (nbits, bits) = reader.read(7) {
        if nbits < 7 {
            bits <<= (7 - nbits);
        }
        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let next_bits;
            let b1 = 0xC2; /* 11000010 */
            let b2 = 0x80; /* 10000000 */
            let first_bit;
            if let (next_nbits, next_bits) = reader.read(7) {
                next_bits <<= (7 - next_nbits);
                if next_nbits == 0 {
                    b1 |= 0x7 << 2; /* 11100 */
                    next_bits = bits;
                } else {
                    b1 |= illegal_index << 2;
                }
                first_bit = (next_bits >> 6) & 1;
                b1 |= first_bit;
                b2 |= next_bits & 0x3F /* 00111111 */;
                if !count_only {
                    if out_index == output.as_ref().map_or(0, |o| o.len()) {
                        return Err(Base122Error::new("output does not have sufficient size"));
                    }
                    output.as_mut().map_or((), |o| o[out_index] = b1);
                    *out_written += 1;
                    out_index += 1;
                }
                if !count_only {
                    if out_index == output.as_ref().map_or(0, |o| o.len()) {
                        return Err(Base122Error::new("output does not have sufficient size"));
                    }
                    output.as_mut().map_or((), |o| o[out_index] = b2);
                    *out_written += 1;
                    out_index += 1;
                }
            } else {
                return Err(Base122Error::new("Unexpected end of input"));
            }
        } else {
            if !count_only {
                if out_index == output.as_ref().map_or(0, |o| o.len()) {
                    return Err(Base122Error::new("output does not have sufficient size"));
                }
                output.as_mut().map_or((), |o| o[out_index] = bits);
                *out_written += 1;
                out_index += 1;
            }
        }
    }
    Ok(())
}
/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    if byte_val & ((1 << 7) - 1) > 0 {
        return Err(Base122Error::new("Encoded data is malformed. Last byte has extra data."));
    }
    let nbits = 8 - (writer.cur_bit % 8);
    if nbits == 8 {
        return Err(Base122Error::new("Decoded data is not a byte multiple"));
    }
    let mask = !(0xFFu << (7 - nbits));
    if (byte_val & mask) > 0 {
        return Err(Base122Error::new("Encoded data is malformed. Last byte has extra data."));
    }
    let byte_val = byte_val >> (7 - nbits);
    if let Err(_) = writer.write(nbits, byte_val) {
        return Err(Base122Error::new("Output does not have sufficient size"));
    }
    Ok(())
}
/// Decode Base122 encoded data to binary
///
/// # Arguments
///
/// * `input` - The Base122 encoded data
///
/// # Returns
///
/// * `Ok(Vec<u8>)` - The decoded binary data
/// * `Err(Base122Error)` - If there was an error during decoding
pub fn decode(input: &[u8]) -> Result<Vec<u8>, Base122Error> {
    let mut output = Vec::with_capacity((input.len() * 8) / 7);
    let mut writer = BitWriter::new(None, 0);
    let mut out_written = 0;
    decode_internal(input, &mut writer, &mut out_written)?;
    Ok(Vec::from(writer.output.unwrap()))
}
/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut cur_byte = 0;
    while cur_byte < input.len() {
        if (input[cur_byte] >> 7) == 0 {
            let cur_byte_val = input[cur_byte];
            if !writer.write(7, cur_byte_val)? {
                return Err(Base122Error::new("Output does not have sufficient size"));
            }
        } else {
            let cur_byte_val = input[cur_byte];
            let next_byte_val;
            let illegal_index;
            if (cur_byte_val & 0xE2) != 0xC2 {
                return Err(Base122Error::new("First byte of two byte sequence malformed"));
            }
            if cur_byte + 1 == input.len() {
                return Err(Base122Error::new("Two byte sequence is missing second byte"));
            }
            cur_byte += 1;
            next_byte_val = input[cur_byte];
            if (next_byte_val & 0xC0) != 0x80 {
                return Err(Base122Error::new("Second byte of two byte sequence malformed"));
            }
            illegal_index = (cur_byte_val & 0x1Cu) >> 2;
            if illegal_index == 0x7 {
                let last_byte_val;
                if cur_byte + 1 != input.len() {
                    return Err(Base122Error::new("Got unexpected extra data after shortened two byte sequence"));
                }
                last_byte_val = cur_byte_val;
                last_byte_val <<= 6;
                last_byte_val |= next_byte_val & 0x3Fu;
                if !writer.write(7, last_byte_val)? {
                    return Err(Base122Error::new("Output does not have sufficient size"));
                }
            } else if illegal_index < ILLEGALS.len() as u8 {
                if !writer.write(7, ILLEGALS[illegal_index as usize])? {
                    return Err(Base122Error::new("Output does not have sufficient size"));
                }
                let second_byte_val = cur_byte_val;
                second_byte_val <<= 6;
                second_byte_val |= next_byte_val & 0x3Fu;
                if !writer.write(7, second_byte_val)? {
                    return Err(Base122Error::new("Output does not have sufficient size"));
                }
            } else {
                return Err(Base122Error::new("Got unrecognized illegal index"));
            }
        }
        cur_byte += 1;
    }
    writer.cur_bit /= 8;
    *out_written = writer.cur_bit;
    Ok(())
}
```

This Rust code implements the Base122 encoding and decoding logic based on the provided C code. It includes error handling, bit reading and writing functionality, and adheres to the specified rules and constraints.