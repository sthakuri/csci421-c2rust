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
        self.argc = (buf[0] & 0xF) as i16;
        self.buf.clear();
        self.buf.extend_from_slice(&buf[1..]);
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// An `Option<String>` representing the next decoded argument or `None` if no more arguments are available.
    pub fn decode_arg(&mut self) -> Option<String> {
        if self.buf.len() < 5 {
            return None;
        }

        let len = ((self.buf[1] as u32) << 24)
            | ((self.buf[2] as u32) << 16)
            | ((self.buf[3] as u32) << 8)
            | (self.buf[4] as u32);

        if self.buf.len() < 5 + len as usize {
            return None;
        }

        let arg = String::from_utf8(self.buf[5..5 + len as usize].to_vec()).unwrap();
        self.buf.drain(..(5 + len as usize));
        Some(arg)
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
    let mut buf = vec![((AMP_VERSION << 4) | argv.len() as i16) as u8];

    for arg in argv {
        let len_bytes = [
            (arg.len() >> 24) as u8,
            (arg.len() >> 16) as u8,
            (arg.len() >> 8) as u8,
            (arg.len() & 0xFF) as u8,
        ];
        buf.extend(len_bytes);
        buf.extend(arg.as_bytes());
    }

    buf
}
```