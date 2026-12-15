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
        if nbits == 0 || self.byte_pos >= self.input.len() {
            return (0, 0);
        }

        let mut bits_read = nbits.min((8 - self.bit_pos) as u8);
        let mut value = (self.input[self.byte_pos] >> self.bit_pos) & ((1 << bits_read) - 1);

        self.bit_pos += bits_read as usize;
        if self.bit_pos >= 8 {
            self.byte_pos += 1;
            self.bit_pos -= 8;
        }

        if bits_read < nbits && self.byte_pos < self.input.len() {
            let remaining_bits = nbits - bits_read;
            value <<= remaining_bits;
            value |= self.input[self.byte_pos] & ((1 << remaining_bits) - 1);
            self.bit_pos += remaining_bits as usize;
            if self.bit_pos >= 8 {
                self.byte_pos += 1;
                self.bit_pos -= 8;
            }
            bits_read = nbits;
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

        if self.cur_bit + nbits as usize > self.len * 8 {
            return Err(Base122Error::new("Output does not have sufficient size"));
        }

        let byte_pos = self.cur_bit / 8;
        let bit_pos = self.cur_bit % 8;

        if let Some(output) = self.output.as_deref_mut() {
            let mut two_bytes = (output[byte_pos] as u16) << 8;
            if byte_pos + 1 < self.len {
                two_bytes |= output[byte_pos + 1] as u16;
            }

            let shifted_value = (value as u16) << (8 + (8 - bit_pos) - nbits as usize);
            let mask = ((1u16 << nbits) - 1) << (8 + (8 - bit_pos) - nbits as usize);
            two_bytes = (two_bytes & !mask) | shifted_value;

            output[byte_pos] = (two_bytes >> 8) as u8;
            if bit_pos + nbits as usize > 8 {
                output[byte_pos + 1] = two_bytes as u8;
            }
        }

        self.cur_bit += nbits as usize;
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
    ILLEGALS.iter().position(|&v| v == val).unwrap() as u8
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
    let mut output = vec![0; input.len() * 2]; // Upper bound estimate
    encode_internal(input, Some(&mut output), &mut out_written)?;
    output.truncate(out_written);
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut writer = BitWriter::new(output, output.map_or(0, |o| o.len()));
    let mut bits;

    while let (_, b) = reader.read(7) {
        if b == 0 {
            break;
        }

        bits = b;
        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let (next_nbits, next_bits) = reader.read(7);

            let b1 = if next_nbits == 0 {
                0xC2 | ((illegal_index << 2) & 0x1C) | 0x4 // 11000010 + illegal_index<<2 + 0100
            } else {
                0xC2 | ((illegal_index << 2) & 0x1C) // 11000010 + illegal_index<<2
            };
            let b2 = if next_nbits == 0 {
                next_bits << 1
            } else {
                0x80 | (next_bits & 0x3F) // 10000000 + next_bits
            };

            writer.write(8, b1)?;
            writer.write(8, b2)?;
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
    if writer.write(nbits as u8, byte_val)? > writer.len {
        error.message = "Output does not have sufficient size".to_string();
        return Err(Base122Error::new(&error.message));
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
    let mut error = Base122Error::new("");
    let mut out_written = 0;
    let mut output = vec![0; input.len() * 2]; // Upper bound estimate
    decode_internal(input, &mut BitWriter::new(Some(&mut output), output.len()), &mut out_written)?;
    output.truncate(out_written);
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut error = Base122Error::new("");

    for cur_byte in 0..input.len() {
        if input[cur_byte] >> 7 == 0 {
            // One byte sequence.
            let cur_byte_val = input[cur_byte];
            if cur_byte + 1 == input.len() {
                write_last_7(writer, cur_byte_val, &mut error)?;
            } else {
                writer.write(7, cur_byte_val)?;
            }
        } else {
            // Two byte sequence.
            let cur_byte_val = input[cur_byte];
            let next_byte_val;
            let illegal_index;
            if (cur_byte_val & 0xE2) != 0xC2 {
                error.message = "First byte of two byte sequence malformed".to_string();
                return Err(Base122Error::new(&error.message));
            }
            if cur_byte + 1 == input.len() {
                error.message = "Two byte sequence is missing second byte".to_string();
                return Err(Base122Error::new(&error.message));
            }
            cur_byte += 1;
            next_byte_val = input[cur_byte];
            if (next_byte_val & 0xC0) != 0x80 {
                error.message = "Second byte of two byte sequence malformed".to_string();
                return Err(Base122Error::new(&error.message));
            }

            illegal_index = (cur_byte_val & 0x1C) >> 2;
            if illegal_index == 0x7 {
                // This is a shortened two byte sequence.
                if cur_byte + 1 != input.len() {
                    error.message = "Got unexpected extra data after shortened two byte sequence".to_string();
                    return Err(Base122Error::new(&error.message));
                }

                let last_byte_val = (cur_byte_val << 6) | (next_byte_val & 0x3F);
                write_last_7(writer, last_byte_val, &mut error)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize])?;
                let second_byte_val = (cur_byte_val << 6) | (next_byte_val & 0x3F);
                writer.write(7, second_byte_val)?;
            } else {
                error.message = "Got unrecognized illegal index".to_string();
                return Err(Base122Error::new(&error.message));
            }
        }
    }

    *out_written = writer.cur_bit / 8;
    Ok(())
}
```