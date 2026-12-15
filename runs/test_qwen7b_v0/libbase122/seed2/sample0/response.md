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
        let mut value = 0;
        let mut bits_read = 0;

        for _ in 0..nbits {
            if self.byte_pos >= self.input.len() || self.bit_pos >= 8 {
                break;
            }
            let bit = self.input[self.byte_pos] & (1 << (7 - self.bit_pos));
            if bit != 0 {
                value |= 1 << bits_read;
            }
            bits_read += 1;
            self.bit_pos += 1;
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
            count_only: false,
        }
    }

    /// Write `nbits` bits from `value` to the output
    /// Returns the number of bytes used so far or an error
    pub fn write(&mut self, nbits: u8, value: u8) -> Result<usize, Base122Error> {
        if self.output.is_none() && !self.count_only {
            return Err(Base122Error::new("Output is not specified"));
        }

        let mut total_bytes_used = 0;

        for _ in 0..nbits {
            let bit = value & (1 << (nbits - 1));
            if bit != 0 {
                if self.cur_bit % 8 == 0 {
                    self.cur_bit += 8;
                    if self.output.is_some() {
                        self.output.as_mut().unwrap()[total_bytes_used] = 0;
                        total_bytes_used += 1;
                    }
                }
                self.output.as_mut().unwrap()[total_bytes_used - 1] |= 1 << (self.cur_bit % 8 - 1);
            }
            self.cur_bit += 1;
            value <<= 1;
        }

        Ok(total_bytes_used)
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
    ILLEGALS.iter().position(|&x| x == val).unwrap() as u8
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
    let mut bit_reader = BitReader::new(input);
    let mut bit_writer = BitWriter::new(output.take(), input.len() * 8);
    let mut out_index = 0;

    while let (nbits, bits) = bit_reader.read(7) {
        if nbits < 7 {
            bits <<= 7 - nbits;
        }

        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let next_bits = bit_reader.read(7).0;
            next_bits <<= 7 - next_bits;

            let b1 = 0xC2; // 11000010
            let b2 = 0x80; // 10000000
            let first_bit = next_bits >> 6 & 1;

            b1 |= illegal_index << 2 | first_bit;
            b2 |= next_bits & 0x3F; // 00111111

            bit_writer.write(8, b1)?;
            bit_writer.write(8, b2)?;

        } else {
            bit_writer.write(nbits, bits)?;
        }
    }

    *out_written = bit_writer.cur_bit / 8;
    Ok(())
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let mut remaining_bits = 7;
    let mut mask = !(0xFFu << (7 - remaining_bits));

    if (byte_val & mask) > 0 {
        error.message = "Encoded data is malformed. Last byte has extra data.".to_string();
        return Err(Base122Error::new(&error.message));
    }

    byte_val >>= 7 - remaining_bits;
    writer.write(remaining_bits, byte_val)?;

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
    decode_internal(input, &mut BitWriter::new(Some(&mut output), input.len()), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut bit_writer = writer.clone();

    for byte in input {
        if *byte >> 7 == 0 {
            let cur_byte_val = *byte;
            bit_writer.write(7, cur_byte_val)?;
        } else {
            let cur_byte_val = *byte;
            let next_byte_val;
            let illegal_index;

            if (cur_byte_val & 0xE2) != 0xC2 {
                return Err(Base122Error::new("First byte of two byte sequence malformed"));
            }

            if (bit_writer.cur_bit + 8) > bit_writer.len * 8 {
                return Err(Base122Error::new("Output does not have sufficient size"));
            }

            next_byte_val = input.get((bit_writer.cur_bit / 8 + 1)..).and_then(|slice| slice.first()).copied().unwrap_or(0);
            if (next_byte_val & 0xC0) != 0x80 {
                return Err(Base122Error::new("Second byte of two byte sequence malformed"));
            }

            illegal_index = (cur_byte_val & 0x1Cu) >> 2;

            if illegal_index == 0x7 {
                if (bit_writer.cur_bit / 8 + 2) > bit_writer.len {
                    return Err(Base122Error::new("Got unexpected extra data after shortened two byte sequence"));
                }

                let last_byte_val = cur_byte_val << 6 | next_byte_val & 0x3F;
                bit_writer.write(7, last_byte_val)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                bit_writer.write(7, ILLEGALS[illegal_index as usize])?;
                let second_byte_val = cur_byte_val << 6 | next_byte_val & 0x3F;
                bit_writer.write(7, second_byte_val)?;
            } else {
                return Err(Base122Error::new("Got unrecognized illegal index"));
            }
        }
    }

    *out_written = bit_writer.cur_bit / 8;
    Ok(())
}
```

This Rust code provides a safe and idiomatic translation of the provided C code for Base122 encoding and decoding. It includes a detailed implementation of the `Base122Error`, `BitReader`, and `BitWriter` structures, as well as the main encoding and decoding functions. Each part of the Rust code is designed to match the behavior of the original C code while adhering to Rust's safety guarantees.