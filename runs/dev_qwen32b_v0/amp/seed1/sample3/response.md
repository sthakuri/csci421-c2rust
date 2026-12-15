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
    pub buf: String,
    /// Cursor position in the buffer.
    cursor: usize,
}

impl Amp {
    /// Creates a new Amp message.
    pub fn new() -> Self {
        Amp {
            version: 0,
            argc: 0,
            buf: String::new(),
            cursor: 0,
        }
    }

    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A string slice containing the encoded message.
    pub fn decode(&mut self, buf: &str) {
        let bytes = buf.as_bytes();
        self.version = (bytes[0] >> 4) as i16;
        self.argc = (bytes[0] & 0x0f) as i16;
        self.buf = buf.to_string();
        self.cursor = 1;
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let bytes = self.buf[self.cursor..].as_bytes();
        let len = (bytes[0] as u32) << 24
            | (bytes[1] as u32) << 16
            | (bytes[2] as u32) << 8
            | (bytes[3] as u32);
        self.cursor += 4;

        let start = self.cursor;
        self.cursor += len as usize;
        &self.buf[start..self.cursor]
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

    // Calculate total length and individual lengths
    for arg in argv {
        len += 4 + arg.len();
        lengths.push(arg.len());
    }

    // Create buffer with total length
    let mut buf = vec![0u8; len];
    buf[0] = ((AMP_VERSION << 4) | (argv.len() as u8)) as u8;
    let mut pos = 1;

    // Encode each argument
    for (&arg_len, arg) in lengths.iter().zip(argv) {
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

This Rust code mirrors the functionality of the provided C code, implementing the encoding and decoding of AMP messages without using `unsafe` operations. It uses Rust's standard library features to handle strings and byte manipulation.