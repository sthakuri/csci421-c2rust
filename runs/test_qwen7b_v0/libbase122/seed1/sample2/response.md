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
        for _ in 0..nbits {
            if self.bit_pos >= 8 {
                self.byte_pos += 1;
                self.bit_pos = 0;
            }
            if self.byte_pos < self.input.len() {
                result = (result << 1) | (self.input[self.byte_pos] >> (7 - self.bit_pos) & 1);
                self.bit_pos += 1;
            }
        }
        (nbits, result)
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
        if self.output.is_none() {
            return Ok(0);
        }
        let output = self.output.as_mut().unwrap();
        let bit_len = output.len() * 8;
        if self.cur_bit + nbits as usize > bit_len {
            return Err(Base122Error::new("Output does not have sufficient size"));
        }

        let mut pos = self.cur_bit / 8;
        let mut bit_pos = self.cur_bit % 8;
        let mut bits_to_write = nbits as usize;

        while bits_to_write > 0 {
            let write_bits = std::cmp::min(8 - bit_pos, bits_to_write);
            let mask = (1 << write_bits) - 1;
            let bit_value = (value >> (bits_to_write - write_bits)) & mask;
            output[pos] &= !(mask << (8 - bit_pos));
            output[pos] |= bit_value << (8 - bit_pos);
            bits_to_write -= write_bits;
            pos += 1;
            bit_pos = 0;
        }

        self.cur_bit += nbits as usize;
        Ok((self.cur_bit / 8))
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
    ILLEGALS.iter().position(|&x| x == val).map_or(255, |x| x as u8)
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
    encode_internal(input, Some(&mut output), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut writer = BitWriter::new(output.take(), usize::MAX);
    for &byte in input {
        if is_illegal(byte) {
            let illegal_index = get_illegal_index(byte);
            if illegal_index == 0x7 || illegal_index >= ILLEGALS.len() as u8 {
                return Err(Base122Error::new("Got unrecognized illegal index"));
            }
            let next_byte = writer.read(7).1;
            writer.write(7, ILLEGALS[illegal_index as usize]).unwrap();
            writer.write(7, next_byte).unwrap();
        } else {
            writer.write(7, byte).unwrap();
        }
    }
    *out_written = writer.cur_bit / 8;
    Ok(())
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let nbits = 7;
    let mask = (1 << nbits) - 1;
    let byte_value = (byte_val >> (8 - nbits)) & mask;
    if bitwriter_write(writer, nbits, byte_value)? == -1 {
        error.message = "Output does not have sufficient size".to_string();
        return Err(*error);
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
    let mut output = Vec::new();
    decode_internal(input, &mut BitWriter::new(Some(&mut output), usize::MAX), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    while reader.byte_pos < reader.input.len() {
        let (bits_read, byte_val) = reader.read(8);
        if bits_read == 0 {
            break;
        }
        if byte_val >> 7 == 0 {
            writer.write(7, byte_val).unwrap();
        } else if byte_val & 0xE2 == 0xC2 {
            if reader.byte_pos + 1 == reader.input.len() {
                return Err(Base122Error::new("Two byte sequence is missing second byte"));
            }
            reader.byte_pos += 1;
            let (bits_read, next_byte_val) = reader.read(8);
            if bits_read == 0 {
                break;
            }
            if next_byte_val & 0xC0 != 0x80 {
                return Err(Base122Error::new("Second byte of two byte sequence malformed"));
            }
            let illegal_index = (byte_val & 0x1Cu) >> 2;
            if illegal_index == 0x7 {
                let last_byte_val = byte_val;
                last_byte_val <<= 6;
                last_byte_val |= next_byte_val & 0x3Fu;
                writer.write(7, last_byte_val).unwrap();
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize]).unwrap();
                let second_byte_val = byte_val;
                second_byte_val <<= 6;
                second_byte_val |= next_byte_val & 0x3Fu;
                writer.write(7, second_byte_val).unwrap();
            } else {
                return Err(Base122Error::new("Got unrecognized illegal index"));
            }
        } else {
            return Err(Base122Error::new("First byte of two byte sequence malformed"));
        }
    }
    *out_written = writer.cur_bit / 8;
    Ok(())
}
```