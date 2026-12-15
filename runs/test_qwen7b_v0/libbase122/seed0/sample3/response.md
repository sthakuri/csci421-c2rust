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
    pub fn read(&mut self, nbits: u8) -> (usize, u8) {
        let mut result = 0;
        let mut bits_read = 0;

        while bits_read < nbits as usize && self.byte_pos < self.input.len() {
            let current_byte = self.input[self.byte_pos];
            let bits_to_take = std::cmp::min(8 - self.bit_pos as u8, nbits - bits_read as u8);
            result <<= bits_to_take;
            result |= (current_byte >> (8 - bits_to_take - self.bit_pos)) & ((1 << bits_to_take) - 1);
            self.bit_pos += bits_to_take;
            if self.bit_pos >= 8 {
                self.bit_pos -= 8;
                self.byte_pos += 1;
            }
            bits_read += bits_to_take as usize;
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
        if nbits == 0 || nbits > 8 {
            return Err(Base122Error::new("Invalid number of bits"));
        }

        if self.output.is_none() && !self.count_only {
            return Err(Base122Error::new("Output is not specified and not counting only"));
        }

        let output = self.output.as_mut().unwrap_or(&mut []);
        let byte_pos = self.cur_bit / 8;
        let bit_pos = self.cur_bit % 8;
        let mut bits_left = 8 - bit_pos;

        while nbits > 0 {
            let to_write = std::cmp::min(bits_left, nbits);
            let mask = ((1 << to_write) - 1) << (bits_left - to_write);
            let shifted_value = (value >> (nbits - to_write)) & mask;
            output[byte_pos] &= !(mask << bit_pos);
            output[byte_pos] |= shifted_value << bit_pos;
            self.cur_bit += to_write as usize;
            nbits -= to_write;
            bits_left -= to_write;
            if bits_left == 0 {
                byte_pos += 1;
                bits_left = 8;
            }
        }

        Ok(byte_pos + 1)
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
    ILLEGALS.iter().position(|&x| x == val).unwrap_or(255)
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
    let mut output = Vec::with_capacity(input.len());
    let mut writer = BitWriter::new(Some(&mut output), output.capacity());

    for &byte in input {
        if is_illegal(byte) {
            let illegal_index = get_illegal_index(byte);
            if illegal_index == 255 {
                return Err(Base122Error::new("Got unrecognized illegal index"));
            }

            if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, illegal_index)?;
            }

            let next_byte = match writer.write(7, byte) {
                Ok(_) => 0,
                Err(_) => return Err(Base122Error::new("Output does not have sufficient size")),
            };

            let b1 = 0xC2 | (illegal_index << 2) | (next_byte >> 6);
            let b2 = 0x80 | (next_byte & 0x3F);
            writer.write(8, b1)?;
            writer.write(8, b2)?;
        } else {
            writer.write(7, byte)?;
        }
    }

    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    unimplemented!()
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let nbits = 7;
    let mask = !(0xFFu << (7 - nbits));
    if (byte_val & mask) > 0 {
        *error = Base122Error::new("Encoded data is malformed. Last byte has extra data.");
        return Err(*error);
    }

    let byte_val = byte_val >> (7 - nbits);
    if writer.write(nbits, byte_val)? == -1 {
        *error = Base122Error::new("Output does not have sufficient size");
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
    let mut output = Vec::with_capacity(input.len());
    let mut reader = BitReader::new(input);
    let mut writer = BitWriter::new(None, output.capacity());
    let mut out_written = 0;

    let mut cur_byte = 0;
    while cur_byte < input.len() {
        if input[cur_byte] >> 7 == 0 {
            // One byte sequence.
            let cur_byte_val = input[cur_byte];
            writer.write(7, cur_byte_val)?;
            cur_byte += 1;
        } else {
            // Two byte sequence.
            let cur_byte_val = input[cur_byte];
            if (cur_byte_val & 0xE2) != 0xC2 {
                return Err(Base122Error::new("First byte of two byte sequence malformed"));
            }
            if cur_byte + 1 == input.len() {
                return Err(Base122Error::new("Two byte sequence is missing second byte"));
            }
            cur_byte += 1;
            let next_byte_val = input[cur_byte];
            if (next_byte_val & 0xC0) != 0x80 {
                return Err(Base122Error::new("Second byte of two byte sequence malformed"));
            }

            let illegal_index = (cur_byte_val & 0x1Cu) >> 2;
            if illegal_index == 0x7 {
                if cur_byte + 1 != input.len() {
                    return Err(Base122Error::new("Got unexpected extra data after shortened two byte sequence"));
                }
                let last_byte_val = cur_byte_val << 6 | next_byte_val & 0x3F;
                writer.write(7, last_byte_val)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize])?;
                let second_byte_val = cur_byte_val << 6 | next_byte_val & 0x3F;
                writer.write(7, second_byte_val)?;
            } else {
                return Err(Base122Error::new("Got unrecognized illegal index"));
            }
            cur_byte += 1;
        }
    }

    *out_written = writer.cur_bit / 8;
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    unimplemented!()
}
```