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
        self.argc = buf[0] & 0xf as i16;
        self.buf = vec![0; buf.len() - 1];
        self.buf.copy_from_slice(&buf[1..]);
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A `Result<&str, &'static str>` representing the next decoded argument or an error.
    pub fn decode_arg(&mut self) -> Result<&str, &'static str> {
        if self.buf.is_empty() {
            return Err("No more arguments");
        }
        let len = read_u32_be(&self.buf[..4]);
        if self.buf.len() < 4 + len as usize {
            return Err("Buffer too short for argument");
        }
        let arg = std::str::from_utf8(&self.buf[4..4 + len as usize]).map_err(|_| "Invalid UTF-8")?;
        self.buf.drain(..4 + len as usize);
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
    for arg in argv.iter() {
        len += 4 + arg.len();
    }

    let mut buf = Vec::with_capacity(len);
    buf.push((AMP_VERSION << 4 | argv.len() as u8) as u8);

    for arg in argv.iter() {
        write_u32_be(&mut buf, arg.len() as u32);
        buf.extend_from_slice(arg.as_bytes());
    }

    buf
}

/// Reads a 32-bit unsigned integer in big-endian format.
fn read_u32_be(buf: &[u8]) -> u32 {
    assert!(buf.len() >= 4);
    (buf[0] as u32) << 24 | (buf[1] as u32) << 16 | (buf[2] as u32) << 8 | buf[3] as u32
}

/// Writes a 32-bit unsigned integer in big-endian format.
fn write_u32_be(buf: &mut [u8], n: u32) {
    assert!(buf.len() >= 4);
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```
This Rust translation maintains the structure and behavior of the original C code while adhering to Rust's safety guarantees. The `Amp` struct now holds a `Vec<u8>` for the buffer, and all operations ensure that the buffer is properly managed and updated. The `decode_arg` method returns a `Result` to handle potential errors gracefully.