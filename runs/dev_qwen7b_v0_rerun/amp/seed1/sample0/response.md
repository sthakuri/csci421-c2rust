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
        self.version = ((buf[0] as i16) >> 4) & 0xf;
        self.argc = (buf[0] as i16) & 0xf;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let len = u32::from_le_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]);
        let arg = &self.buf[4..4 + len as usize];
        self.buf = self.buf[4 + len as usize..].to_vec();
        std::str::from_utf8(arg).unwrap()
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
    let mut len: usize = 1;
    let lens: Vec<usize> = argv.iter().map(|s| {
        len += 4;
        s.len()
    }).collect();

    for l in lens.iter() {
        len += l;
    }

    let mut buf = vec![0; len];
    buf[0] = (AMP_VERSION as u8) << 4 | argv.len() as u8;

    let mut offset = 1;
    for arg in argv.iter() {
        let arg_len = arg.len();
        buf[offset..offset + 4].copy_from_slice(&arg_len.to_le_bytes());
        offset += 4;
        buf[offset..offset + arg_len].copy_from_slice(arg.as_bytes());
        offset += arg_len;
    }

    buf
}
```

This Rust implementation translates the C code into idiomatic Rust while adhering to the rules provided. The `Amp` struct is used to represent the message, and methods `decode`, `decode_arg`, and `amp_encode` are implemented to match the behavior of the C functions. The encoding and decoding logic has been carefully translated to ensure correctness.