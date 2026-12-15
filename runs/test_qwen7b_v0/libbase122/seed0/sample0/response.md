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
            if self.bit_pos == 8 {
                self.byte_pos += 1;
                self.bit_pos = 0;
            }

            if self.byte_pos >= self.input.len() {
                break;
            }

            let byte = self.input[self.byte_pos];
            let bit = (byte >> (7 - self.bit_pos)) & 1;
            result = (result << 1) | bit;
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
            return Err(Base122Error::new("Output buffer is not provided"));
        }

        let mut byte_pos = self.cur_bit / 8;
        let mut bit_pos = self.cur_bit % 8;
        let mut current_byte = 0;

        for i in 0..nbits {
            let bit = ((value >> (nbits - i - 1)) & 1) as u8;
            if bit_pos == 8 {
                if self.output.is_some() {
                    self.output.as_mut().unwrap()[byte_pos] = current_byte;
                }
                byte_pos += 1;
                bit_pos = 0;
                current_byte = 0;
            }
            current_byte = (current_byte << 1) | bit;
            bit_pos += 1;
        }

        if bit_pos > 0 {
            if self.output.is_some() {
                self.output.as_mut().unwrap()[byte_pos] = current_byte;
            }
            byte_pos += 1;
        }

        self.cur_bit += nbits as usize;
        Ok(byte_pos)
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
    ILLEGALS.iter().position(|&x| x == val).map_or(255, |pos| pos as u8)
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
    let mut output = Vec::with_capacity(input.len() * 10); // Arbitrary initial capacity
    encode_internal(input, Some(&mut output), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut writer = BitWriter::new(output.take(), input.len() * 10);

    while reader.byte_pos < reader.input.len() {
        let (nbits, bits) = reader.read(7);
        if nbits < 7 {
            bits <<= 7 - nbits;
        }

        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let next_bits = reader.read(7).0;

            if next_bits == 0 {
                writer.write(9, 0b11100110)?; // Special case for no next bits
            } else {
                writer.write(8, 0b11000010 | (illegal_index << 2))?;
                writer.write(6, next_bits << 2)?;
            }
        } else {
            writer.write(7, bits)?;
        }
    }

    *out_written = writer.cur_bit;
    output.replace(writer.output.take());
    Ok(())
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let nbits = 8 - (writer.cur_bit % 8);
    if nbits == 8 {
        error.message = "Decoded data is not a byte multiple".to_string();
        return Err(*error);
    }

    let mask = !(0xFFu8 << (7 - nbits));
    if byte_val & mask > 0 {
        error.message = "Encoded data is malformed. Last byte has extra data.".to_string();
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
    let mut output = Vec::with_capacity(input.len() * 10); // Arbitrary initial capacity
    decode_internal(input, &mut BitWriter::new(Some(&mut output), input.len() * 10), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut error = Base122Error::new("");

    while reader.byte_pos < reader.input.len() {
        let (nbits, bits) = reader.read(7);

        if bits >> 7 == 0 {
            writer.write(7, bits)?;
        } else if bits >> 6 == 0b11 {
            let next_bits = reader.read(7).0;

            if (bits & 0xE2) != 0xC2 {
                error.message = "First byte of two byte sequence malformed".to_string();
                return Err(error.clone());
            }

            if next_bits == 0 {
                error.message = "Two byte sequence is missing second byte".to_string();
                return Err(error.clone());
            }

            let illegal_index = (bits & 0x1Cu) >> 2;

            if illegal_index == 0x7 {
                let last_byte_val = bits | (next_bits << 6);
                writer.write(7, last_byte_val)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize])?;
                writer.write(7, bits | (next_bits << 6))?;
            } else {
                error.message = "Got unrecognized illegal index".to_string();
                return Err(error.clone());
            }
        }
    }

    *out_written = writer.cur_bit / 8;
    Ok(())
}
```
This Rust translation maintains the functionality of the original C code, adhering to the rules provided. The `Base122Error` struct implements `Debug`, `Clone`, `fmt::Display`, and `Error` traits to provide comprehensive error handling. The `BitReader` and `BitWriter` structs handle reading and writing bits efficiently, respectively. The `encode` and `decode` functions convert binary data to Base122 and vice versa, using internal helper functions to manage the encoding and decoding processes.