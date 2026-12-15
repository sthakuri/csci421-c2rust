### FILE: src/amp.rs

```rust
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
        self.argc = (buf[0] & 0x0F) as i16;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> Result<&str, &'static str> {
        if self.buf.len() < 5 {
            return Err("Buffer is too short");
        }

        let len = ((self.buf[1] as u32) << 24)
            | ((self.buf[2] as u32) << 16)
            | ((self.buf[3] as u32) << 8)
            | (self.buf[4] as u32);

        if self.buf.len() < 5 + len as usize {
            return Err("Buffer is too short");
        }

        let arg = std::str::from_utf8(&self.buf[5..5 + len as usize]).map_err(|_| "Invalid UTF-8")?;
        self.buf = self.buf[5 + len as usize..].to_vec();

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
/// A `Vec<u8>` containing the encoded message.
pub fn amp_encode(argv: &[&str]) -> Vec<u8> {
    let mut len = 1;
    for arg in argv.iter() {
        len += 4 + arg.len();
    }

    let mut buf = vec![0; len];
    buf[0] = (AMP_VERSION << 4) | argv.len() as u8;

    let mut offset = 1;
    for arg in argv.iter() {
        let arg_len = arg.len();
        buf[offset] = (arg_len >> 24) as u8;
        buf[offset + 1] = (arg_len >> 16) as u8;
        buf[offset + 2] = (arg_len >> 8) as u8;
        buf[offset + 3] = arg_len as u8;
        buf[offset + 4..offset + 4 + arg_len].copy_from_slice(arg.as_bytes());
        offset += 4 + arg_len;
    }

    buf
}
```