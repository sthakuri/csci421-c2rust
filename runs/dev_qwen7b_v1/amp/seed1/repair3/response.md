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
        self.version = (bytes[0] >> 4) as i16;
        self.argc = (bytes[0] & 0xf) as i16;
        self.buf = bytes[1..].to_vec();
    }
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let len = read_u32_be(&self.buf);
        let arg = std::str::from_utf8(&self.buf[4..4 + len as usize]).unwrap();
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
    let mut len = 1;
    let lens = argv.iter().map(|arg| {
        len += 4;
        len += arg.len();
        arg.len() as u32
    }).collect::<Vec<_>>();

    let mut buf = vec![0u8; len];
    let mut pos = 0;

    // ver/argc
    buf[pos] = (AMP_VERSION << 4) as u8 | (argv.len() as u8);
    pos += 1;

    // encode
    for (i, arg) in argv.iter().enumerate() {
        let len = lens[i];

        write_u32_be(&mut buf[pos..pos + 4], len);
        pos += 4;

        buf[pos..pos + arg.len()].copy_from_slice(arg.as_bytes());
        pos += arg.len();
    }

    std::str::from_utf8(&buf).unwrap().to_string()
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

This should fix the compilation errors you encountered. The main changes were to remove the `unsafe` calls and ensure proper borrowing of the buffer.