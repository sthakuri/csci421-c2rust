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
        let mut bits_read = 0;
        let mut value = 0;
        while bits_read < nbits && self.byte_pos < self.input.len() {
            let byte = self.input[self.byte_pos];
            let remaining_bits = 8 - self.bit_pos;
            let to_read = std::cmp::min(nbits - bits_read, remaining_bits);
            let mask = ((1 << to_read) - 1) << (remaining_bits - to_read);
            value |= ((byte & mask) >> (remaining_bits - to_read)) << (nbits - bits_read - to_read);
            bits_read += to_read;
            self.bit_pos += to_read;
            if self.bit_pos >= 8 {
                self.bit_pos = 0;
                self.byte_pos += 1;
            }
        }
        (bits_read, value)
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
    pub fn write(&mut self, nbits: u8, value: u8) -> Result<usize, Base122Error> {
        if self.output.is_none() && !self.count_only {
            return Err(Base122Error::new("Output buffer is not provided"));
        }
        let mut bytes_used = 0;
        for i in 0..nbits {
            let bit = (value >> (nbits - i - 1)) & 1;
            if self.count_only {
                self.cur_bit += 1;
                continue;
            }
            if self.cur_bit % 8 == 0 {
                if self.output.as_mut().unwrap().len() <= self.cur_bit / 8 {
                    return Err(Base122Error::new("Output does not have sufficient size"));
                }
                self.output.as_mut().unwrap()[self.cur_bit / 8] = 0;
                bytes_used += 1;
            }
            if bit == 1 {
                self.output.as_mut().unwrap()[self.cur_bit / 8] |= 1 << (7 - self.cur_bit % 8);
            }
            self.cur_bit += 1;
        }
        Ok(bytes_used)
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
        None => panic!("Illegal character not found"),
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
    let mut writer = BitWriter::new(Some(&mut output), usize::MAX);
    encode_internal(input, &mut writer)?;
    Ok(output)
}
/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut writer: &mut BitWriter) -> Result<(), Base122Error> {
    for &byte in input {
        if is_illegal(byte) {
            let illegal_index = get_illegal_index(byte);
            let mut next_byte = 0;
            let mut next_nbits = writer.read(7).0;
            if next_nbits > 0 {
                next_byte = writer.read(next_nbits).1;
                next_byte <<= (7 - next_nbits);
            }
            let b1 = 0xC2 | (illegal_index << 2);
            let b2 = (next_byte & 0x3F) | (next_byte >> 6);
            writer.write(8, b1)?;
            writer.write(8, b2)?;
        } else {
            writer.write(8, byte)?;
        }
    }
    Ok(())
}
/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let nbits = 7;
    let mask = !(0xFFu8 << (7 - nbits));
    if (byte_val & mask) > 0 {
        *error = Base122Error::new("Encoded data is malformed. Last byte has extra data.");
        return Err(*error);
    }
    let byte_val = byte_val >> (7 - nbits);
    writer.write(nbits, byte_val)?;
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
    let mut output = Vec::new();
    let mut writer = BitWriter::new(Some(&mut output), usize::MAX);
    decode_internal(input, &mut writer)?;
    Ok(output)
}
/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    while reader.byte_pos < reader.input.len() {
        let byte_val = reader.read(8).1;
        if byte_val >> 7 == 0 {
            writer.write(8, byte_val)?;
        } else {
            let mut next_byte_val = 0;
            let mut next_nbits = reader.read(7).0;
            if next_nbits > 0 {
                next_byte_val = reader.read(next_nbits).1;
                next_byte_val <<= (7 - next_nbits);
            }
            if (byte_val & 0xE2) != 0xC2 {
                *writer.error = Base122Error::new("First byte of two byte sequence malformed");
                return Err(*writer.error);
            }
            if reader.byte_pos + 1 == reader.input.len() {
                *writer.error = Base122Error::new("Two byte sequence is missing second byte");
                return Err(*writer.error);
            }
            reader.byte_pos += 1;
            let next_byte_val = reader.read(8).1;
            if (next_byte_val & 0xC0) != 0x80 {
                *writer.error = Base122Error::new("Second byte of two byte sequence malformed");
                return Err(*writer.error);
            }
            let illegal_index = (byte_val & 0x1Cu) >> 2;
            if illegal_index == 0x7 {
                if reader.byte_pos + 1 != reader.input.len() {
                    *writer.error = Base122Error::new("Got unexpected extra data after shortened two byte sequence");
                    return Err(*writer.error);
                }
                let last_byte_val = (byte_val << 6) | next_byte_val;
                writer.write(8, last_byte_val)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize])?;
                let last_byte_val = (byte_val << 6) | next_byte_val;
                writer.write(8, last_byte_val)?;
            } else {
                *writer.error = Base122Error::new("Got unrecognized illegal index");
                return Err(*writer.error);
            }
        }
    }
    Ok(())
}
```