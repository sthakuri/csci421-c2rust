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
    /// * `buf` - A string slice containing the encoded message.
    pub fn decode(&mut self, buf: &[u8]) {
        self.version = (buf[0] as i16) >> 4;
        self.argc = buf[0] as i16 & 0xf;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let len = u32::from_be_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]);
        self.buf.drain(..4);
        std::str::from_utf8(&self.buf[..len as usize]).unwrap()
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
pub fn amp_encode(argv: &[&str]) -> Vec<u8> {
    let mut len: usize = 1;
    let mut lens: Vec<usize> = vec![];

    // Calculate total length
    for arg in argv.iter() {
        len += 4;
        lens.push(arg.len());
        len += lens.last().unwrap();
    }

    // Allocate buffer
    let mut buf = Vec::with_capacity(len);
    buf.push((AMP_VERSION << 4) | argv.len() as i16);

    // Encode arguments
    for arg in argv.iter() {
        let arg_len = arg.len();
        buf.extend_from_slice(&arg_len.to_be_bytes());
        buf.extend_from_slice(arg.as_bytes());
    }

    buf
}
```