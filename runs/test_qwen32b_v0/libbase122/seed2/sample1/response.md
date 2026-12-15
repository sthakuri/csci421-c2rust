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
        let mut bits_read = 0;
        let mut value = 0;
        while bits_read < nbits && self.byte_pos < self.input.len() {
            let remaining_bits_in_byte = 8 - self.bit_pos;
            let bits_to_read = if remaining_bits_in_byte >= (nbits - bits_read) {
                nbits - bits_read
            } else {
                remaining_bits_in_byte as u8
            };

            let mask = (1 << bits_to_read) - 1;
            let byte = self.input[self.byte_pos];
            value <<= bits_to_read;
            value |= (byte >> (remaining_bits_in_byte - bits_to_read as usize)) & mask;

            bits_read += bits_to_read;
            self.bit_pos += bits_to_read as usize;
            if self.bit_pos == 8 {
                self.byte_pos += 1;
                self.bit_pos = 0;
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
            count_only: output.is_none(),
        }
    }

    /// Write `nbits` bits from `value` to the output
    /// Returns the number of bytes used so far or an error
    pub fn write(&mut self, nbits: u8, value: u8) -> Result<usize, Base122Error> {
        if self.count_only {
            self.cur_bit += nbits as usize;
            return Ok(self.cur_bit / 8);
        }

        let mut bits_written = 0;
        while bits_written < nbits {
            let remaining_bits_in_byte = 8 - (self.cur_bit % 8);
            let bits_to_write = if remaining_bits_in_byte >= (nbits - bits_written) {
                nbits - bits_written
            } else {
                remaining_bits_in_byte as u8
            };

            let mask = (1 << bits_to_write) - 1;
            let byte_index = self.cur_bit / 8;
            if byte_index >= self.len {
                return Err(Base122Error::new("Output does not have sufficient size"));
            }

            match &mut self.output {
                Some(output) => {
                    let byte = output[byte_index];
                    let shift = remaining_bits_in_byte - bits_to_write as usize;
                    output[byte_index] = byte | ((value >> shift) & mask) << shift;
                }
                None => unreachable!(), // Should never happen due to count_only check
            }

            bits_written += bits_to_write;
            self.cur_bit += bits_to_write as usize;
        }

        Ok(self.cur_bit / 8)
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
    ILLEGALS.iter().position(|&v| v == val).unwrap_or_else(|| panic!("unreachable")) as u8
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
    let mut out_written = 0;
    let mut buffer = vec![0; input.len() * 2]; // Upper bound estimate
    encode_internal(input, Some(&mut buffer), &mut out_written)?;
    buffer.truncate(out_written);
    Ok(buffer)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut writer = BitWriter::new(output, output.as_ref().map_or(0, |o| o.len()));
    let mut bits: u8;
    let mut nbits: u8;

    loop {
        (nbits, bits) = reader.read(7);
        if nbits == 0 {
            break;
        }

        if nbits < 7 {
            bits <<= 7 - nbits;
        }

        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let (next_nbits, next_bits) = reader.read(7);
            if next_nbits == 0 {
                let b1 = 0xC2 | ((illegal_index << 2) & 0x3C) | (next_bits >> 5) & 1;
                let b2 = 0x80 | (next_bits & 0x1F);
                writer.write(8, b1)?;
                writer.write(8, b2)?;
            } else {
                let b1 = 0xC2 | ((illegal_index << 2) & 0x3C) | (next_bits >> 6) & 1;
                let b2 = 0x80 | (next_bits & 0x3F);
                writer.write(8, b1)?;
                writer.write(8, b2)?;
            }
        } else {
            writer.write(7, bits)?;
        }
    }

    *out_written = writer.cur_bit / 8;
    Ok(())
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let nbits = 8 - (writer.cur_bit % 8);
    if nbits == 8 {
        error.message = "Decoded data is not a byte multiple".to_string();
        return Err(Base122Error::new(&error.message));
    }
    let mask = !(0xFFu8 << (7 - nbits));
    if (byte_val & mask) > 0 {
        error.message = "Encoded data is malformed. Last byte has extra data.".to_string();
        return Err(Base122Error::new(&error.message));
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
    let mut out_written = 0;
    let mut buffer = vec![0; input.len() * 2]; // Upper bound estimate
    let mut error = Base122Error::new("");
    decode_internal(input, &mut BitWriter::new(Some(&mut buffer), buffer.len()), &mut out_written)?;
    buffer.truncate(out_written);
    Ok(buffer)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut error = Base122Error::new("");

    for i in 0..input.len() {
        let cur_byte_val = input[i];
        if cur_byte_val >> 7 == 0 {
            write_last_7(writer, cur_byte_val, &mut error)?;
        } else {
            if (cur_byte_val & 0xE2) != 0xC2 {
                error.message = "First byte of two byte sequence malformed".to_string();
                return Err(Base122Error::new(&error.message));
            }
            if i + 1 == input.len() {
                error.message = "Two byte sequence is missing second byte".to_string();
                return Err(Base122Error::new(&error.message));
            }
            let next_byte_val = input[i + 1];
            if (next_byte_val & 0xC0) != 0x80 {
                error.message = "Second byte of two byte sequence malformed".to_string();
                return Err(Base122Error::new(&error.message));
            }
            let illegal_index = (cur_byte_val & 0x1C) >> 2;
            if illegal_index == 0x7 {
                if i + 1 != input.len() {
                    error.message = "Got unexpected extra data after shortened two byte sequence".to_string();
                    return Err(Base122Error::new(&error.message));
                }
                let last_byte_val = (cur_byte_val << 6) | (next_byte_val & 0x3F);
                write_last_7(writer, last_byte_val, &mut error)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize])?;
                let second_byte_val = (cur_byte_val << 6) | (next_byte_val & 0x3F);
                write_last_7(writer, second_byte_val, &mut error)?;
            } else {
                error.message = "Got unrecognized illegal index".to_string();
                return Err(Base122Error::new(&error.message));
            }
            i += 1; // Skip the next byte as it was part of a two-byte sequence
        }
    }

    *out_written = writer.cur_bit / 8;
    Ok(())
}
```

This Rust translation of the C project ensures that all public interfaces remain unchanged while implementing the functionality in a safe and idiomatic manner using only the Rust standard library. The `BitReader` and `BitWriter` structures handle bit-level operations, and the `encode` and `decode` functions manage the encoding and decoding processes, respectively.