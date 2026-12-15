### FILE: src/amp.rs
```rust
use std::str;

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
    /// Cursor for decoding arguments.
    cursor: usize,
}
impl Amp {
    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A string slice containing the encoded message.
    pub fn decode(&mut self, buf: &[u8]) {
        self.version = (buf[0] >> 4) as i16;
        self.argc = (buf[0] & 0xf) as i16;
        self.buf = buf[1..].to_vec();
        self.cursor = 0;
    }
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        if self.cursor >= self.buf.len() {
            return "";
        }

        let len = read_u32_be(&self.buf[self.cursor..]);
        self.cursor += 4;

        if self.cursor + len as usize > self.buf.len() {
            return "";
        }

        let arg = &self.buf[self.cursor..self.cursor + len as usize];
        self.cursor += len as usize;

        str::from_utf8(arg).unwrap_or("")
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
/// A `String` containing the encoded message.
pub fn amp_encode(argv: &[&str]) -> String {
    let mut len = 1;
    let mut lens = vec![0; argv.len()];

    // Calculate total length
    for (i, arg) in argv.iter().enumerate() {
        len += 4;
        lens[i] = arg.len();
        len += lens[i];
    }

    let mut buf = vec![0; len];
    let mut pos = 0;

    // Set version and argc
    buf[pos] = ((AMP_VERSION << 4) | argv.len() as u8) as u8;
    pos += 1;

    // Encode each argument
    for (i, arg) in argv.iter().enumerate() {
        write_u32_be(&mut buf[pos..], lens[i] as u32);
        pos += 4;
        buf[pos..pos + lens[i]].copy_from_slice(arg.as_bytes());
        pos += lens[i];
    }

    String::from_utf8(buf).unwrap_or_else(|_| String::new())
}

// Helper function to read a big-endian u32 from a byte slice
fn read_u32_be(buf: &[u8]) -> u32 {
    ((buf[0] as u32) << 24) |
    ((buf[1] as u32) << 16) |
    ((buf[2] as u32) << 8) |
    (buf[3] as u32)
}

// Helper function to write a big-endian u32 to a byte slice
fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```

This Rust translation maintains the structure and functionality of the original C code while adhering to safe Rust practices. It uses vectors to handle dynamic memory allocation and provides helper functions for reading and writing big-endian integers.