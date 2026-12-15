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
        self.version = (buf[0] >> 4) as i16;
        self.argc = (buf[0] & 0xF) as i16;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let len = u32::from(self.buf[0]) << 24
            | u32::from(self.buf[1]) << 16
            | u32::from(self.buf[2]) << 8
            | u32::from(self.buf[3]);

        let arg_bytes = &self.buf[4..(4 + len as usize)];
        self.buf.drain(..(4 + len as usize));
        std::str::from_utf8(arg_bytes).unwrap()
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
    let mut len: usize = 1;

    for arg in argv.iter() {
        len += 4 + arg.len();
    }

    let mut buf = vec![0; len];
    let mut pos = 0;

    buf[pos] = (AMP_VERSION << 4) as u8 | (argv.len() as u8 & 0xF);
    pos += 1;

    for arg in argv.iter() {
        let arg_len = arg.len();
        buf[pos] = (arg_len >> 24) as u8;
        buf[pos + 1] = (arg_len >> 16) as u8;
        buf[pos + 2] = (arg_len >> 8) as u8;
        buf[pos + 3] = arg_len as u8;
        pos += 4;
        buf[pos..pos + arg_len].copy_from_slice(arg.as_bytes());
        pos += arg_len;
    }

    String::from_utf8(buf).unwrap()
}
```

This Rust translation maintains the structure and functionality of the original C code while adhering to Rust's safety guarantees and idiomatic practices. The `Amp` struct is used to represent the message, and the `decode`, `decode_arg`, and `amp_encode` functions implement the required behavior.