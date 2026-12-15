### FILE: src/amp.rs
```rust
use std::fmt::Write;

/// Protocol version.
pub const AMP_VERSION: i16 = 1;

/// Message struct.
pub struct Amp {
    /// Protocol version.
    pub version: i16,
    /// Number of arguments.
    pub argc: i16,
    /// Encoded buffer.
    pub buf: String,
}

impl Amp {
    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A string slice containing the encoded message.
    pub fn decode(&mut self, buf: &str) {
        let bytes = buf.as_bytes();
        self.version = (bytes[0] as i16) >> 4;
        self.argc = bytes[0] & 0xF;
        self.buf = String::from_utf8_lossy(&bytes[1..]).to_string();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> Result<&str, &'static str> {
        if self.buf.len() < 5 {
            return Err("Buffer too short");
        }

        let len = read_u32_be(self.buf.as_bytes());
        if self.buf.len() < 5 + len as usize {
            return Err("Buffer too short");
        }

        let arg = &self.buf[5..5 + len as usize];
        self.buf = self.buf[5 + len as usize..].to_string();
        Ok(arg)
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
    let mut buf = String::new();

    // Write version and argc
    let mut header: [u8; 1] = [0];
    header[0] = (AMP_VERSION << 4) as u8 | argv.len() as u8;
    buf.push_str(std::str::from_utf8(&header).unwrap());

    // Write arguments
    for arg in argv.iter() {
        let len = arg.len();
        buf.write_all(&len.to_be_bytes()).unwrap();
        buf.push_str(arg);
    }

    buf
}

fn read_u32_be(bytes: &[u8]) -> u32 {
    ((bytes[0] as u32) << 24) |
    ((bytes[1] as u32) << 16) |
    ((bytes[2] as u32) << 8) |
    (bytes[3] as u32)
}
```