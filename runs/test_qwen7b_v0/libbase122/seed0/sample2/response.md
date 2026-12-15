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
            if self.bit_pos == 8 {
                self.byte_pos += 1;
                self.bit_pos = 0;
            }
            let bit = (self.input[self.byte_pos] >> (7 - self.bit_pos)) & 1;
            result = (result << 1) | bit;
            self.bit_pos += 1;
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
    pub fn write(&mut self, nbits: u8, value: u8) -> Result<(), Base122Error> {
        if self.output.is_none() && !self.count_only {
            return Err(Base122Error::new("Output buffer is not provided"));
        }
        if self.count_only {
            self.cur_bit += nbits as usize;
            return Ok(());
        }
        if self.cur_bit + nbits as usize > self.len * 8 {
            return Err(Base122Error::new("Output does not have sufficient size"));
        }

        let mut current_byte_pos = self.cur_bit / 8;
        let mut current_bit_pos = self.cur_bit % 8;
        let mut shifted_value = value << (8 - nbits);

        while nbits > 0 {
            let bits_to_write = if current_bit_pos + nbits >= 8 {
                8 - current_bit_pos
            } else {
                nbits
            };
            let mask = (1 << bits_to_write) - 1;
            let bits_to_mask = shifted_value & mask;
            shifted_value >>= bits_to_write;
            self.output.as_mut().unwrap()[current_byte_pos] &= !(mask << current_bit_pos);
            self.output.as_mut().unwrap()[current_byte_pos] |= bits_to_mask << current_bit_pos;
            nbits -= bits_to_write;
            current_bit_pos += bits_to_write;
            if current_bit_pos == 8 {
                current_byte_pos += 1;
                current_bit_pos = 0;
            }
        }

        self.cur_bit += nbits as usize;
        Ok(())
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
        None => panic!("Unreachable"),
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
    let mut writer = BitWriter::new(Some(&mut output), 0);
    encode_internal(input, Some(&mut writer), &mut 0)?;
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut writer: Option<&mut BitWriter>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    while let (nbits, bits) = reader.read(7) {
        if nbits < 7 {
            bits <<= (7 - nbits);
        }

        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let (first_byte, second_byte) = encode_illegal(illegal_index)?;

            if let Some(w) = &mut writer {
                w.write(7, first_byte)?;
                w.write(7, second_byte)?;
            }
        } else {
            if let Some(w) = &mut writer {
                w.write(7, bits)?;
            }
        }
    }
    *out_written = writer.as_ref().map_or(0, |w| w.cur_bit / 8);
    Ok(())
}

fn encode_illegal(index: u8) -> Result<(u8, u8), Base122Error> {
    if index >= ILLEGALS.len() as u8 {
        return Err(Base122Error::new("Got unrecognized illegal index"));
    }

    let first_byte = 0xC2 | (index << 2);
    let second_byte = 0x80 | (ILLEGALS[index as usize] & 0x3F);
    Ok((first_byte, second_byte))
}

/// Write the last 7 bits of byteVal for decoding.
/// Returns an error if byteVal has 1 bits exceeding the last byte boundary.
fn write_last_7(writer: &mut BitWriter, byte_val: u8, error: &mut Base122Error) -> Result<(), Base122Error> {
    if byte_val & 0xFE == 0 {
        return Err(Base122Error::new("Decoded data is not a byte multiple"));
    }

    let mut shifted_value = byte_val << (8 - writer.cur_bit % 8);
    while writer.cur_bit % 8 != 0 {
        if let Some(w) = &mut writer.output {
            w[writer.cur_bit / 8] &= !(1 << (7 - writer.cur_bit % 8));
            w[writer.cur_bit / 8] |= shifted_value & 1 << (7 - writer.cur_bit % 8);
        }
        writer.cur_bit += 1;
        shifted_value >>= 1;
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
    let mut writer = BitWriter::new(Some(&mut output), 0);
    decode_internal(input, &mut writer, &mut 0)?;
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    while let (nbits, bits) = reader.read(7) {
        if bits < 0xC0 || bits >= 0xF8 {
            if let Some(w) = &mut writer.output {
                w.write(7, bits)?;
            }
        } else if bits < 0xD0 {
            if let Some(w) = &mut writer.output {
                w.write(7, bits)?;
            }
        } else {
            let illegal_index = ((bits & 0x1C) >> 2) as usize;
            let byte_val = ILLEGALS[illegal_index];
            if let Some(w) = &mut writer.output {
                w.write(7, byte_val)?;
            }
        }
    }
    *out_written = writer.cur_bit / 8;
    Ok(())
}
```