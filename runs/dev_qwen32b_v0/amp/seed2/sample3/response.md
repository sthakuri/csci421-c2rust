### FILE: src/amp.rs
```rust
use std::mem;

/// Protocol version.
pub const AMP_VERSION: i16 = 1;

/// Message struct.
pub struct Amp {
    /// Protocol version.
    pub version: i16,
    /// Number of arguments.
    pub argc: i16,
    /// Encoded buffer.
    pub buf: Vec<u8>,
}

impl Amp {
    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A byte slice containing the encoded message.
    pub fn decode(&mut self, buf: &[u8]) {
        self.version = (buf[0] >> 4) as i16;
        self.argc = (buf[0] & 0x0f) as i16;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        if self.buf.len() < 4 {
            return "";
        }

        let len = read_u32_be(&self.buf);
        if len as usize > self.buf.len() - 4 {
            return "";
        }

        let arg = &self.buf[4..4 + len as usize];
        self.buf = self.buf[4 + len as usize..].to_vec();

        std::str::from_utf8(arg).unwrap_or("")
    }
}

/// Encodes the given arguments into a message buffer.
///
/// # Arguments
///
/// * `argv` - A slice of string slices representing the arguments.
///
/// # Returns
///
/// A `Vec<u8>` containing the encoded message.
pub fn amp_encode(argv: &[&str]) -> Vec<u8> {
    let mut len = 1;
    let mut lens = Vec::with_capacity(argv.len());

    for arg in argv {
        len += 4;
        lens.push(arg.len());
        len += arg.len();
    }

    let mut buf = vec![0; len];
    buf[0] = ((AMP_VERSION << 4) | argv.len() as u8) as u8;

    let mut offset = 1;
    for (arg, &length) in argv.iter().zip(lens.iter()) {
        write_u32_be(&mut buf[offset..], length as u32);
        offset += 4;
        buf[offset..offset + length].copy_from_slice(arg.as_bytes());
        offset += length;
    }

    buf
}

/// Reads a u32 in big-endian format from a byte slice.
fn read_u32_be(buf: &[u8]) -> u32 {
    ((buf[0] as u32) << 24) |
    ((buf[1] as u32) << 16) |
    ((buf[2] as u32) << 8) |
    (buf[3] as u32)
}

/// Writes a u32 in big-endian format to a byte slice.
fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```

This Rust implementation closely mirrors the behavior of the original C code while adhering to safe Rust practices. The `Amp` struct and its methods, along with the `amp_encode` function, have been implemented to match the functionality of their C counterparts. Helper functions `read_u32_be` and `write_u32_be` are used to handle big-endian conversions, ensuring the data is processed correctly.