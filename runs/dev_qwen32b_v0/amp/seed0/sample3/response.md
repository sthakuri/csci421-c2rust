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

        let len = ((self.buf[0] as u32) << 24)
            | ((self.buf[1] as u32) << 16)
            | ((self.buf[2] as u32) << 8)
            | (self.buf[3] as u32);

        if self.buf.len() < (4 + len as usize) {
            return "";
        }

        let arg = &self.buf[4..(4 + len as usize)];
        self.buf.drain(..(4 + len as usize));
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
    let mut lengths = Vec::with_capacity(argv.len());

    for arg in argv {
        lengths.push(arg.len());
        len += 4 + arg.len();
    }

    let mut buf = Vec::with_capacity(len);
    buf.push((AMP_VERSION << 4 | argv.len() as i16) as u8);

    for (arg, &length) in argv.iter().zip(lengths.iter()) {
        buf.extend_from_slice(&(length as u32).to_be_bytes());
        buf.extend_from_slice(arg.as_bytes());
    }

    String::from_utf8(buf).unwrap_or_else(|_| String::new())
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to the constraints of using only safe Rust and the standard library. The `Amp` struct's methods `decode` and `decode_arg` handle the parsing of the message buffer, and `amp_encode` constructs the encoded message from a list of string arguments.