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
        self.version = buf[0] as i16 >> 4;
        self.argc = buf[0] as i16 & 0xf;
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
        self.buf = self.buf[(4 + len as usize)..].to_vec();

        std::str::from_utf8(arg_bytes).unwrap_or("")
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
    let mut lens: Vec<usize> = Vec::new();

    // Calculate total length needed
    for arg in argv {
        len += 4;
        lens.push(arg.len());
        len += arg.len();
    }

    // Allocate buffer
    let mut buf = vec![0; len];
    let mut ptr = &mut buf[..];

    // Version and argument count
    ptr[0] = (AMP_VERSION as u8) << 4 | (argv.len() as u8);
    ptr = &mut ptr[1..];

    // Encode each argument
    for &arg in argv {
        let arg_len = arg.len();
        ptr[0] = (arg_len >> 24) as u8;
        ptr[1] = (arg_len >> 16) as u8;
        ptr[2] = (arg_len >> 8) as u8;
        ptr[3] = arg_len as u8;
        ptr = &mut ptr[4..];
        ptr.copy_from_slice(arg.as_bytes());
        ptr = &mut ptr[arg_len..];
    }

    buf
}
```

This Rust implementation follows the same logic as the provided C code, ensuring that it is safe and adheres to the Rust language conventions. The `Amp` struct holds the message data and provides methods to decode the message and individual arguments. The `amp_encode` function constructs the encoded message buffer.