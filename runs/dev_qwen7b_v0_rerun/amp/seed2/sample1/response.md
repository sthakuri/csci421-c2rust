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
        self.version = buf[0] as i16 >> 4;
        self.argc = buf[0] as i16 & 0xF;
        self.buf = buf[1..].to_vec();
    }
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> Result<&str, &'static str> {
        let len = self.read_u32_be();
        if self.buf.len() < len as usize + 4 {
            return Err("Not enough data for argument");
        }
        let arg = std::str::from_utf8(&self.buf[4..len as usize + 4]).map_err(|_| "Invalid UTF-8")?;
        self.buf.drain(..len as usize + 4);
        Ok(arg)
    }
    fn read_u32_be(&self) -> u32 {
        ((self.buf[0] as u32) << 24)
            | ((self.buf[1] as u32) << 16)
            | ((self.buf[2] as u32) << 8)
            | (self.buf[3] as u32)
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
    let mut lens = vec![0; argv.len()];
    
    // Calculate total length
    for (i, arg) in argv.iter().enumerate() {
        len += 4 + arg.len();
        lens[i] = arg.len() as u32;
    }

    // Allocate buffer
    let mut buf = vec![0; len];
    let mut ret = buf.as_mut_slice();

    // Version and argc
    ret[0] = (AMP_VERSION << 4 | argv.len() as i16) as u8;

    // Encode arguments
    let mut ptr = &mut ret[1..];
    for arg_len in lens {
        write_u32_be(ptr, arg_len);
        ptr = &mut ptr[4..];
        ptr.write_all(arg.as_bytes()).unwrap();
        ptr = &mut ptr[arg.len()..];
    }

    buf
}
fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```