```rust
// FILE: src/base122.rs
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
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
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

        for _ in 0..nbits {
            if self.bit_pos >= 8 {
                self.byte_pos += 1;
                self.bit_pos = 0;
            }

            if self.byte_pos >= self.input.len() {
                break;
            }

            result <<= 1;
            result |= (self.input[self.byte_pos] >> (7 - self.bit_pos)) & 1;
            self.bit_pos += 1;
            bits_read += 1;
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
    pub fn write(&mut self, nbits: u8, value: u8) -> Result<usize, Base122Error> {
        if self.output.is_none() && !self.count_only {
            return Err(Base122Error::new("Output cannot be None unless counting only"));
        }

        let mut byte_index = self.cur_bit / 8;
        let mut bit_index = self.cur_bit % 8;

        for i in 0..nbits {
            if self.count_only {
                self.cur_bit += 1;
            } else {
                let current_byte = self.output.as_mut().unwrap()[byte_index];
                let shifted_value = value >> (nbits - i - 1);
                let bit_to_set = shifted_value & 1;
                let bit_mask = 1 << bit_index;

                if bit_index == 0 {
                    self.output.as_mut().unwrap()[byte_index] = bit_to_set << 7;
                    byte_index += 1;
                    bit_index = 0;
                } else {
                    self.output.as_mut().unwrap()[byte_index] |= bit_to_set << (7 - bit_index);
                    bit_index -= 1;
                }
            }
        }

        self.cur_bit += nbits;
        Ok((self.cur_bit + 7) / 8)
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
        None => panic!("Unrecognized illegal index"),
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
    encode_internal(input, Some(&mut output), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut writer = BitWriter::new(output.take(), input.len() * 8);

    for byte in input {
        let (nbits, bits) = BitReader::new(byte).read(7);
        if nbits < 7 {
            let adjusted_bits = bits << (7 - nbits);
            if is_illegal(adjusted_bits) {
                let illegal_index = get_illegal_index(adjusted_bits);
                let mut next_byte_bits = BitReader::new(byte).read(7).1;
                if next_byte_bits == 0 {
                    next_byte_bits = adjusted_bits;
                } else {
                    next_byte_bits = (illegal_index << 2) | next_byte_bits;
                }

                let first_bit = (next_byte_bits >> 6) & 1;
                let b1 = 0xC2 | first_bit;
                let b2 = (next_byte_bits & 0x3F) | 0x80;

                writer.write(8, b1)?;
                writer.write(8, b2)?;
            } else {
                writer.write(8, bits)?;
            }
        } else {
            writer.write(8, bits)?;
        }
    }

    *output = Some(writer.output.unwrap());
    *out_written = writer.cur_bit / 8;
    Ok(())
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let nbits = 8 - (writer.cur_bit % 8);
    if nbits == 8 {
        error.message = "Decoded data is not a byte multiple".to_string();
        return Err(error.clone());
    }

    let mask = !(0xFFu << (7 - nbits));
    if (byte_val & mask) > 0 {
        error.message = "Encoded data is malformed. Last byte has extra data.".to_string();
        return Err(error.clone());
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
    let mut output = vec![0; input.len()];
    let mut writer = BitWriter::new(Some(&mut output), input.len() * 8);
    let mut out_written = 0;

    decode_internal(input, &mut writer, &mut out_written)?;

    output.truncate(out_written);
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut error = Base122Error::new("");

    for &byte in input {
        if byte >> 7 == 0 {
            // One byte sequence
            writer.write(8, byte)?;
        } else if (byte & 0xE2) == 0xC2 {
            // Two byte sequence
            if input.len() - input.iter().position(|&x| x == byte).unwrap() == 1 {
                error.message = "Two byte sequence is missing second byte".to_string();
                return Err(error.clone());
            }

            let next_byte = input[input.iter().position(|&x| x == byte).unwrap() + 1];
            if (next_byte & 0xC0) != 0x80 {
                error.message = "Second byte of two byte sequence malformed".to_string();
                return Err(error.clone());
            }

            let illegal_index = (byte & 0x1Cu) >> 2;
            if illegal_index == 0x7 {
                // Shortened two byte sequence
                if input.len() - input.iter().position(|&x| x == byte).unwrap() != 2 {
                    error.message = "Got unexpected extra data after shortened two byte sequence".to_string();
                    return Err(error.clone());
                }

                let last_byte_val = (byte << 6) | (next_byte & 0x3F);
                writer.write(8, last_byte_val)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(8, ILLEGALS[illegal_index as usize])?;
                let second_byte_val = (byte << 6) | (next_byte & 0x3F);
                writer.write(8, second_byte_val)?;
            } else {
                error.message = "Got unrecognized illegal index".to_string();
                return Err(error.clone());
            }
        } else {
            error.message = "First byte of two byte sequence malformed".to_string();
            return Err(error.clone());
        }
    }

    *out_written = writer.cur_bit / 8;
    Ok(())
}
```