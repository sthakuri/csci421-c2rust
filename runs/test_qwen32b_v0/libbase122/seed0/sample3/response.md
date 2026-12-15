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
        if nbits > 8 || nbits == 0 {
            return (0, 0);
        }

        let mut bits_read = 0;
        let mut value = 0;
        let mut remaining_bits = nbits;

        while remaining_bits > 0 {
            let bits_in_current_byte = 8 - self.bit_pos as u8;
            let bits_to_read = remaining_bits.min(bits_in_current_byte);
            let mask = (1 << bits_to_read) - 1;
            value <<= bits_to_read;
            value |= (self.input[self.byte_pos] >> (bits_in_current_byte - bits_to_read)) & mask;
            self.bit_pos += bits_to_read as usize;
            bits_read += bits_to_read;
            remaining_bits -= bits_to_read;

            if self.bit_pos >= 8 {
                self.byte_pos += 1;
                self.bit_pos %= 8;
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
        if nbits > 8 || nbits == 0 {
            return Ok(self.cur_bit / 8);
        }

        if !self.count_only && self.cur_bit + nbits as usize > self.len * 8 {
            return Err(Base122Error::new("Output does not have sufficient size"));
        }

        let mut bits_to_write = nbits;
        let mut value = value;

        while bits_to_write > 0 {
            let bits_in_current_byte = 8 - (self.cur_bit % 8) as u8;
            let bits_to_write_now = bits_to_write.min(bits_in_current_byte);
            let mask = (1 << bits_to_write_now) - 1;
            let shifted_value = value >> (bits_to_write - bits_to_write_now);
            let masked_value = shifted_value & mask;

            if let Some(output) = self.output {
                output[self.cur_bit / 8] |= masked_value << (bits_in_current_byte - bits_to_write_now);
            }

            self.cur_bit += bits_to_write_now as usize;
            bits_to_write -= bits_to_write_now;
            value <<= bits_to_write_now;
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
    let mut output = Vec::with_capacity(input.len() * 2); // Upper bound estimate
    encode_internal(input, Some(&mut output), &mut out_written)?;
    output.truncate(out_written);
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut writer = BitWriter::new(output, output.as_ref().map_or(0, |o| o.len()));
    *out_written = 0;

    macro_rules! output_byte {
        ($b:expr) => {
            if writer.count_only {
                *out_written += 1;
            } else {
                writer.write(8, $b)?;
                *out_written += 1;
            }
        };
    }

    loop {
        let (nbits, bits) = reader.read(7);
        if nbits == 0 {
            break;
        }

        let mut bits = bits;
        if nbits < 7 {
            bits <<= 7 - nbits;
        }

        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let (next_nbits, next_bits) = reader.read(7);
            let mut next_bits = next_bits;
            if next_nbits < 7 {
                next_bits <<= 7 - next_nbits;
            }

            let b1 = if next_nbits == 0 {
                0xC2 | ((0x7 << 2) & 0xFF) // 11100
            } else {
                0xC2 | ((illegal_index << 2) & 0xFF)
            };

            let first_bit = (next_bits >> 6) & 1;
            let b2 = 0x80 | (next_bits & 0x3F);

            output_byte!(b1);
            output_byte!(b2);
        } else {
            output_byte!(bits);
        }
    }

    Ok(())
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    let mut nbits = 7;
    let mask = !(0xFFu8 << (7 - nbits));
    if (byte_val & mask) > 0 {
        error.message = "Encoded data is malformed. Last byte has extra data.".to_string();
        return Err(Base122Error::new(&error.message));
    }

    byte_val >>= 7 - nbits;
    writer.write(nbits, byte_val).map_err(|e| {
        error.message = e.message.clone();
        e
    })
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
    let mut output = Vec::with_capacity(input.len()); // Upper bound estimate
    decode_internal(input, &mut BitWriter::new(Some(&mut output), input.len()), &mut out_written)?;
    output.truncate(out_written);
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut error = Base122Error::new("");
    let mut cur_byte = 0;

    macro_rules! write_7 {
        ($val:expr) => {
            if cur_byte + 1 == input.len() {
                write_last_7(writer, $val, &mut error)?;
            } else {
                writer.write(7, $val)?;
            }
        };
    }

    while cur_byte < input.len() {
        if input[cur_byte] >> 7 == 0 {
            // One byte sequence
            let cur_byte_val = input[cur_byte];
            write_7!(cur_byte_val);
        } else {
            // Two byte sequence
            let cur_byte_val = input[cur_byte];
            if (cur_byte_val & 0xE2) != 0xC2 {
                error.message = "First byte of two byte sequence malformed".to_string();
                return Err(error);
            }
            if cur_byte + 1 == input.len() {
                error.message = "Two byte sequence is missing second byte".to_string();
                return Err(error);
            }
            cur_byte += 1;
            let next_byte_val = input[cur_byte];
            if (next_byte_val & 0xC0) != 0x80 {
                error.message = "Second byte of two byte sequence malformed".to_string();
                return Err(error);
            }

            let illegal_index = (cur_byte_val & 0x1C) >> 2;
            if illegal_index == 0x7 {
                if cur_byte + 1 != input.len() {
                    error.message = "Got unexpected extra data after shortened two byte sequence".to_string();
                    return Err(error);
                }

                let mut last_byte_val = cur_byte_val;
                last_byte_val <<= 6;
                last_byte_val |= next_byte_val & 0x3F;
                write_7!(last_byte_val);
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize])?;
                let mut second_byte_val = cur_byte_val;
                second_byte_val <<= 6;
                second_byte_val |= next_byte_val & 0x3F;
                write_7!(second_byte_val);
            } else {
                error.message = "Got unrecognized illegal index".to_string();
                return Err(error);
            }
        }
        cur_byte += 1;
    }

    *out_written = writer.cur_bit / 8;
    Ok(())
}
```