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
        self.version = ((buf[0] >> 4) & 0xF) as i16;
        self.argc = (buf[0] & 0xF) as i16;
        self.buf = buf[1..].to_vec();
    }
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A `Result<String, &'static str>` representing the next decoded argument or an error.
    pub fn decode_arg(&mut self) -> Result<String, &'static str> {
        if self.buf.len() < 5 {
            return Err("Not enough data for a full argument");
        }
        let len = ((self.buf[1] as u32) << 24)
            | ((self.buf[2] as u32) << 16)
            | ((self.buf[3] as u32) << 8)
            | (self.buf[4] as u32);
        if self.buf.len() < 5 + len as usize {
            return Err("Not enough data for the specified argument length");
        }
        let arg = String::from_utf8(self.buf[5..5 + len as usize].to_vec()).map_err(|_| "Invalid UTF-8")?;
        self.buf.drain(..(5 + len as usize));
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
    for arg in argv {
        len += 4 + arg.len();
    }
    let mut buf = vec![0u8; len];
    buf[0] = (AMP_VERSION << 4 | argv.len() as i16) as u8;
    let mut pos = 1;
    for arg in argv {
        let arg_len = arg.len();
        buf[pos] = ((arg_len >> 24) & 0xFF) as u8;
        buf[pos + 1] = ((arg_len >> 16) & 0xFF) as u8;
        buf[pos + 2] = ((arg_len >> 8) & 0xFF) as u8;
        buf[pos + 3] = (arg_len & 0xFF) as u8;
        pos += 4;
        buf[pos..pos + arg_len].copy_from_slice(arg.as_bytes());
        pos += arg_len;
    }
    buf
}
```