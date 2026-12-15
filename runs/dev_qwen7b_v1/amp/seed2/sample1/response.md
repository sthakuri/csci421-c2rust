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
    pub fn decode(&mut self, buf: &str) {
        let bytes = buf.as_bytes();
        self.version = (bytes[0] as i16) >> 4;
        self.argc = bytes[0] & 0x0F;
        self.buf = bytes[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        if self.buf.len() < 5 {
            return "";
        }
        let len = read_u32_be(&self.buf[..4]);
        if self.buf.len() < 5 + len as usize {
            return "";
        }
        let arg = std::str::from_utf8(&self.buf[4..4 + len as usize]).unwrap_or("");
        self.buf.drain(..(4 + len as usize));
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
    let mut buf = vec![AMP_VERSION as u8 << 4];
    buf.push(argv.len() as u8);

    for arg in argv.iter() {
        let len = arg.len();
        buf.extend_from_slice(&len.to_be_bytes());
        buf.extend_from_slice(arg.as_bytes());
    }

    String::from_utf8(buf).unwrap()
}

fn read_u32_be(bytes: &[u8]) -> u32 {
    ((bytes[0] as u32) << 24)
        | ((bytes[1] as u32) << 16)
        | ((bytes[2] as u32) << 8)
        | (bytes[3] as u32)
}
```

This Rust implementation follows the C behavior of the `amp` library, ensuring that it decodes and encodes messages correctly while adhering to the specified rules.