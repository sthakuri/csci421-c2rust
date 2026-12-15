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
        self.version = (buf[0] as i16) >> 4;
        self.argc = buf[0] & 0xf;
        self.buf = buf[1..].to_vec();
    }
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let len = u32::from_be_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]);
        self.buf = self.buf[4..(len as usize + 4)].to_vec();
        std::str::from_utf8(&self.buf[..len as usize]).unwrap()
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
    let mut len: u32 = 1;
    let mut lens = vec![0; argv.len()];

    // Calculate total length
    for (i, arg) in argv.iter().enumerate() {
        len += 4;
        lens[i] = arg.len() as u32;
        len += lens[i];
    }

    // Allocate buffer
    let mut buf = vec![0; len as usize];
    let mut ptr = &mut buf[..];

    // Version/argc
    *ptr = (AMP_VERSION << 4) | argv.len() as i8;
    ptr = &mut ptr[1..];

    // Encode arguments
    for &arg in argv.iter() {
        ptr.write_all(&len.to_be_bytes()).unwrap();
        ptr = &mut ptr[4..];
        ptr.write_all(arg.as_bytes()).unwrap();
        ptr = &mut ptr[arg.len()..];
    }

    buf
}
```