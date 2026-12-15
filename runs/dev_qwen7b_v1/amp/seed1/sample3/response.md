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
        self.argc = (buf[0] & 0xf) as i16;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A `Result<String, &'static str>` representing the next decoded argument.
    pub fn decode_arg(&mut self) -> Result<String, &'static str> {
        let len = read_u32_be(&self.buf[..4]);
        self.buf = self.buf[4..].to_vec();

        let arg = std::str::from_utf8(&self.buf[..len as usize])
            .map_err(|_| "Invalid UTF-8 encoding")?
            .to_string();
        self.buf = self.buf[len as usize..].to_vec();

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
    let lens: Vec<usize> = argv.iter().map(|s| {
        len += 4;
        len += s.len();
        s.len()
    }).collect();

    let mut buf = vec![0; len];
    buf[0] = (AMP_VERSION << 4 | argv.len() as i16) as u8;

    let mut offset = 1;
    for &arg in argv {
        write_u32_be(&mut buf[offset..offset + 4], arg.len() as u32);
        offset += 4;
        buf[offset..offset + arg.len()].copy_from_slice(arg.as_bytes());
        offset += arg.len();
    }

    buf
}

/// Reads a big-endian 32-bit unsigned integer from a byte slice.
fn read_u32_be(buf: &[u8]) -> u32 {
    ((buf[0] as u32) << 24) |
    ((buf[1] as u32) << 16) |
    ((buf[2] as u32) << 8) |
    (buf[3] as u32)
}

/// Writes a big-endian 32-bit unsigned integer to a byte slice.
fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```