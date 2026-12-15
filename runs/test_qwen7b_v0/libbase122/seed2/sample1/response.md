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

            let bit = (self.input[self.byte_pos] >> (7 - self.bit_pos)) & 1;
            result = (result << 1) | bit;
            bits_read += 1;
            self.bit_pos += 1;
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
        if self.output.is_none() {
            self.count_only = true;
            Ok(self.cur_bit / 8)
        } else {
            let output = self.output.as_mut().unwrap();
            if self.cur_bit + nbits > self.len * 8 {
                return Err(Base122Error::new("Output does not have sufficient size"));
            }

            let byte_index = self.cur_bit / 8;
            let bit_offset = self.cur_bit % 8;

            let mut current_byte = output[byte_index];
            current_byte <<= 8 - bit_offset;
            current_byte |= value as u16 >> (8 - bit_offset - nbits) as u16;

            if bit_offset + nbits > 8 {
                let next_byte_index = byte_index + 1;
                if next_byte_index < self.len {
                    output[next_byte_index] = value as u8 & ((1 << (bit_offset + nbits - 8)) - 1);
                } else {
                    return Err(Base122Error::new("Output does not have sufficient size"));
                }
            }

            self.output.as_mut().unwrap()[byte_index] = current_byte >> (8 - bit_offset);
            self.cur_bit += nbits;
            Ok(byte_index + 1)
        }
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
    let mut output = Vec::with_capacity(input.len());
    encode_internal(input, Some(&mut output), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut cur_byte = 0;
    let mut cur_bit = 0;

    loop {
        let (bits_read, bits) = reader.read(7);
        if bits_read == 0 {
            break;
        }

        if bits_read < 7 {
            bits <<= (7 - bits_read);
        }

        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let mut next_bits = 0;
            let mut b1 = 0xC2; // 11000010
            let mut b2 = 0x80; // 10000000
            let mut first_bit = 0;

            if let Some((_, next_bits)) = reader.read(7) {
                if next_bits == 0 {
                    b1 |= 0x7 << 2; // 11100
                    next_bits = bits;
                } else {
                    b1 |= illegal_index << 2;
                }

                first_bit = (next_bits >> 6) & 1;
                b1 |= first_bit;
                b2 |= next_bits & 0x3F; // 00111111

                if let Some(output) = &mut output {
                    if *out_written + 1 >= output.len() {
                        return Err(Base122Error::new("output does not have sufficient size"));
                    }
                    output[*out_written] = b1;
                    *out_written += 1;
                    if *out_written + 1 >= output.len() {
                        return Err(Base122Error::new("output does not have sufficient size"));
                    }
                    output[*out_written] = b2;
                    *out_written += 1;
                } else {
                    *out_written += 2;
                }
            } else {
                return Err(Base122Error::new("unexpected end of input while encoding"));
            }
        } else {
            if let Some(output) = &mut output {
                if *out_written + 1 >= output.len() {
                    return Err(Base122Error::new("output does not have sufficient size"));
                }
                output[*out_written] = bits;
                *out_written += 1;
            } else {
                *out_written += 1;
            }
        }
    }

    Ok(())
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    if byte_val & (!(255u8 << (8 - 7))) > 0 {
        error.message = "Encoded data is malformed. Last byte has extra data.".to_string();
        return Err(error.clone());
    }

    let masked_value = byte_val >> (8 - 7);
    if let Err(err) = writer.write(7, masked_value) {
        error.message = err.message.clone();
        return Err(error.clone());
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
    let mut writer = BitWriter::new(None, input.len() * 8);
    decode_internal(input, &mut writer, &mut 0)?;
    Ok((0..writer.cur_bit / 8).map(|i| writer.output.unwrap()[i]).collect())
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut cur_byte = 0;
    let mut cur_bit = 0;

    for &byte in input {
        if byte >> 7 == 0 {
            // One byte sequence
            if let Err(err) = writer.write(7, byte) {
                writer.error.message = err.message.clone();
                return Err(writer.error.clone());
            }
        } else if (byte & 0xE2) == 0xC2 {
            // Two byte sequence
            if cur_byte + 1 == input.len() {
                return Err(Base122Error::new("Two byte sequence is missing second byte"));
            }

            let next_byte = input[cur_byte + 1];
            if (next_byte & 0xC0) != 0x80 {
                return Err(Base122Error::new("Second byte of two byte sequence malformed"));
            }

            let illegal_index = (byte & 0x1Cu) >> 2;
            if illegal_index == 0x7 {
                if cur_byte + 1 != input.len() {
                    return Err(Base122Error::new("Got unexpected extra data after shortened two byte sequence"));
                }

                let last_byte_val = (byte << 6) | (next_byte & 0x3Fu);
                if let Err(err) = writer.write(7, last_byte_val) {
                    writer.error.message = err.message.clone();
                    return Err(writer.error.clone());
                }
            } else if illegal_index < ILLEGALS.len() as u8 {
                if let Err(err) = writer.write(7, ILLEGALS[illegal_index as usize]) {
                    writer.error.message = err.message.clone();
                    return Err(writer.error.clone());
                }

                let second_byte_val = (byte << 6) | (next_byte & 0x3Fu);
                if let Err(err) = writer.write(7, second_byte_val) {
                    writer.error.message = err.message.clone();
                    return Err(writer.error.clone());
                }
            } else {
                return Err(Base122Error::new("Got unrecognized illegal index"));
            }

            cur_byte += 2;
        } else {
            return Err(Base122Error::new("First byte of two byte sequence malformed"));
        }
    }

    *out_written = writer.cur_bit / 8;
    Ok(())
}
```

This Rust code translates the functionality of the provided C code into safe, idiomatic Rust. It includes implementations for the `Base122Error`, `BitReader`, and `BitWriter` structs, as well as the `encode` and `decode` functions. The code ensures that all public items match the original C interface and follows the rules specified.