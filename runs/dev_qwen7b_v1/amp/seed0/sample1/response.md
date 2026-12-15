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
}
impl Amp {
    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A string slice containing the encoded message.
    pub fn decode(&mut self, buf: &str) {
        let bytes = buf.as_bytes();
        self.version = (bytes[0] >> 4) as i16;
        self.argc = (bytes[0] & 0xF) as i16;
        self.buf = buf[1..].to_string();
    }
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let bytes = self.buf.as_bytes();
        let len = read_u32_be(bytes) as usize;
        let arg = &self.buf[4..4 + len];
        self.buf = self.buf[4 + len..].to_string();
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
    let mut lens = Vec::with_capacity(argv.len());

    // Calculate total length
    for arg in argv.iter() {
        len += 4 + arg.len();
        lens.push(arg.len());
    }

    // Allocate buffer
    let mut buf = vec![0u8; len];
    let mut ptr = &mut buf[..];

    // Version and argc
    *ptr = (AMP_VERSION << 4 | argv.len() as u8) as u8;
    ptr = &mut ptr[1..];

    // Encode arguments
    for (len, arg) in lens.iter().zip(argv.iter()) {
        write_u32_be(ptr, *len);
        ptr = &mut ptr[4..];
        ptr.write_all(arg.as_bytes()).unwrap();
    }

    String::from_utf8(buf).unwrap()
}

fn read_u32_be(buf: &[u8]) -> u32 {
    ((buf[0] as u32) << 24)
        | ((buf[1] as u32) << 16)
        | ((buf[2] as u32) << 8)
        | (buf[3] as u32)
}

fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```