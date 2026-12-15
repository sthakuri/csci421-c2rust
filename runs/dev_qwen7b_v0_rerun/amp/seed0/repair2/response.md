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
        let bytes: Vec<u8> = buf.as_bytes().to_vec();
        self.version = (bytes[0] >> 4) as i16;
        self.argc = (bytes[0] & 0xf) as i16;
        self.buf = String::from_utf8_lossy(&bytes[1..]).into_owned();
    }
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let bytes: Vec<u8> = self.buf.as_bytes().to_vec();
        let len = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let arg = String::from_utf8_lossy(&bytes[4..(4 + len as usize)]).into_owned();
        self.buf = String::from_utf8_lossy(&bytes[(4 + len as usize)..]).into_owned();
        &arg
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

    let mut buf = vec![0u8; len];
    buf[0] = (AMP_VERSION as u8) << 4 | argv.len() as u8;

    let mut offset = 1;
    for arg in argv.iter() {
        let arg_len = arg.len();
        buf[offset..offset + 4].copy_from_slice(&arg_len.to_be_bytes());
        buf[offset + 4..offset + 4 + arg_len].copy_from_slice(arg.as_bytes());
        offset += 4 + arg_len;
    }

    String::from_utf8(buf).unwrap()
}
```