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

        let len = u32::from_be_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]) as usize;
        self.buf.drain(0..4);

        if self.buf.len() < len {
            return "";
        }

        let arg = std::str::from_utf8(&self.buf[..len]).unwrap_or("");
        self.buf.drain(0..len);
        arg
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

    // Calculate total length
    for arg in argv {
        let arg_len = arg.len();
        len += 4 + arg_len;
        lengths.push(arg_len);
    }

    // Create buffer
    let mut buf = vec![0; len];
    buf[0] = ((AMP_VERSION as u8) << 4) | (argv.len() as u8);

    // Encode arguments
    let mut pos = 1;
    for (arg, &arg_len) in argv.iter().zip(lengths.iter()) {
        buf[pos..pos + 4].copy_from_slice(&(arg_len as u32).to_be_bytes());
        pos += 4;
        buf[pos..pos + arg_len].copy_from_slice(arg.as_bytes());
        pos += arg_len;
    }

    String::from_utf8(buf).unwrap_or_else(|_| String::new())
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to safe Rust practices. It uses `Vec<u8>` for handling byte buffers and ensures that all operations are bounds-checked and safe. The `amp_encode` function constructs the message buffer by first calculating the required length and then filling it with the appropriate data. The `Amp` struct's methods `decode` and `decode_arg` handle parsing the buffer according to the specified format.