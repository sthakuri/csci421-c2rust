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
        Base122Error { message: message.to_string() }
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
        BitReader { input, byte_pos: 0, bit_pos: 0 }
    }
    /// Read up to `nbits` from the input, returns (bits_read, value)
    pub fn read(&mut self, nbits: u8) -> (u8, u8) {
        let mut value = 0;
        let mut bits_read = 0;
        while bits_read < nbits && self.byte_pos < self.input.len() {
            let available_bits = 8 - self.bit_pos as u8;
            let take_bits = nbits - bits_read;
            let bits_to_take = if available_bits >= take_bits { take_bits } else { available_bits };
            
            value <<= bits_to_take;
            value |= (self.input[self.byte_pos] >> (8 - self.bit_pos - bits_to_take as usize)) & ((1 << bits_to_take) - 1);
            
            self.bit_pos += bits_to_take as usize;
            if self.bit_pos == 8 {
                self.byte_pos += 1;
                self.bit_pos = 0;
            }
            
            bits_read += bits_to_take;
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
        BitWriter { output, len, cur_bit: 0, count_only: output.is_none() }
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
        
        let mut remaining_bits = nbits;
        let mut remaining_value = value;
        while remaining_bits > 0 {
            let byte_pos = self.cur_bit / 8;
            let bit_pos = self.cur_bit % 8;
            let bits_to_write = if bit_pos > 0 { 8 - bit_pos as u8 } else { 8 };
            let write_bits = if remaining_bits < bits_to_write { remaining_bits } else { bits_to_write };
            
            let mask = (1 << write_bits) - 1;
            let shifted_value = remaining_value >> (remaining_bits - write_bits);
            let masked_value = shifted_value & mask;
            
            if let Some(output) = self.output.as_mut() {
                output[byte_pos] |= masked_value << (8 - bit_pos as u8 - write_bits);
            }
            
            self.cur_bit += write_bits as usize;
            remaining_bits -= write_bits;
            remaining_value >>= write_bits;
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
    let mut output = Vec::with_capacity(input.len() * 2); // conservative estimate
    encode_internal(input, Some(&mut output), &mut out_written)?;
    output.truncate(out_written);
    Ok(output)
}

/// Internal function to perform the encoding
fn encode_internal(input: &[u8], mut output: Option<&mut [u8]>, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut reader = BitReader::new(input);
    let mut writer = BitWriter::new(output, output.map_or(0, |o| o.len()));
    
    while let (_, bits) = reader.read(7) {
        if bits == 0 {
            break;
        }
        
        let mut bits_to_write = bits;
        if is_illegal(bits) {
            let illegal_index = get_illegal_index(bits);
            let (_, next_bits) = reader.read(7);
            let first_bit = next_bits >> 6 & 1;
            let mut b1 = 0xC2 | (illegal_index << 2) | first_bit;
            let b2 = 0x80 | (next_bits & 0x3F);
            writer.write(8, b1)?;
            writer.write(8, b2)?;
            bits_to_write = (bits << 1) | (next_bits >> 7);
        }
        writer.write(7, bits_to_write)?;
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
    writer.write(nbits as u8, byte_val)?;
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
    let mut output = Vec::with_capacity(input.len()); // conservative estimate
    decode_internal(input, &mut BitWriter::new(Some(&mut output), output.len()), &mut out_written)?;
    output.truncate(out_written);
    Ok(output)
}

/// Internal function to perform the decoding
fn decode_internal(input: &[u8], writer: &mut BitWriter, out_written: &mut usize) -> Result<(), Base122Error> {
    let mut error = Base122Error::new("");
    let mut cur_byte = 0;
    
    while cur_byte < input.len() {
        let cur_byte_val = input[cur_byte];
        
        if cur_byte_val >> 7 == 0 {
            writer.write(7, cur_byte_val)?;
        } else {
            if cur_byte + 1 == input.len() {
                error.message = "Two byte sequence is missing second byte".to_string();
                return Err(Base122Error::new(&error.message));
            }
            cur_byte += 1;
            let next_byte_val = input[cur_byte];
            
            if (cur_byte_val & 0xE2) != 0xC2 {
                error.message = "First byte of two byte sequence malformed".to_string();
                return Err(Base122Error::new(&error.message));
            }
            if (next_byte_val & 0xC0) != 0x80 {
                error.message = "Second byte of two byte sequence malformed".to_string();
                return Err(Base122Error::new(&error.message));
            }
            
            let illegal_index = (cur_byte_val & 0x1C) >> 2;
            if illegal_index == 0x7 {
                if cur_byte + 1 != input.len() {
                    error.message = "Got unexpected extra data after shortened two byte sequence".to_string();
                    return Err(Base122Error::new(&error.message));
                }
                
                let last_byte_val = (cur_byte_val << 6) | (next_byte_val & 0x3F);
                writer.write(7, last_byte_val)?;
            } else if illegal_index < ILLEGALS.len() as u8 {
                writer.write(7, ILLEGALS[illegal_index as usize])?;
                let second_byte_val = (cur_byte_val << 6) | (next_byte_val & 0x3F);
                writer.write(7, second_byte_val)?;
            } else {
                error.message = "Got unrecognized illegal index".to_string();
                return Err(Base122Error::new(&error.message));
            }
        }
        cur_byte += 1;
    }
    
    *out_written = writer.cur_bit / 8;
    Ok(())
}
```

This translation preserves the logic and structure of the original C code while adhering to safe Rust practices. The `BitReader` and `BitWriter` structs handle bit-level operations, and the `encode` and `decode` functions manage the overall process of encoding to and decoding from Base122 format. Error handling is done through the `Base122Error` struct, ensuring that all errors are safely managed without using `unsafe` code.