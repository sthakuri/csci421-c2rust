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
    /// Current position in the buffer.
    current_pos: usize,
}

impl Amp {
    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A string slice containing the encoded message.
    pub fn decode(&mut self, buf: &[u8]) {
        self.version = (buf[0] >> 4) as i16;
        self.argc = (buf[0] & 0xf) as i16;
        self.buf = buf.to_vec();
        self.current_pos = 1;
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        if self.current_pos + 4 > self.buf.len() {
            return "";
        }

        let len = self.read_u32_be(self.current_pos);
        self.current_pos += 4;

        if self.current_pos + len as usize > self.buf.len() {
            return "";
        }

        let start = self.current_pos;
        let end = self.current_pos + len as usize;
        self.current_pos = end;

        std::str::from_utf8(&self.buf[start..end]).unwrap_or("")
    }

    /// Reads a u32 big-endian number from the buffer starting at the given position.
    fn read_u32_be(&self, pos: usize) -> u32 {
        ((self.buf[pos] as u32) << 24)
            | ((self.buf[pos + 1] as u32) << 16)
            | ((self.buf[pos + 2] as u32) << 8)
            | (self.buf[pos + 3] as u32)
    }

    /// Writes a u32 big-endian number to the buffer at the given position.
    fn write_u32_be(&self, buf: &mut [u8], pos: usize, n: u32) {
        buf[pos] = (n >> 24) as u8;
        buf[pos + 1] = (n >> 16) as u8;
        buf[pos + 2] = (n >> 8) as u8;
        buf[pos + 3] = n as u8;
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
    let mut lens = vec![0; argv.len()];

    // Calculate total length
    for (i, arg) in argv.iter().enumerate() {
        lens[i] = arg.len();
        len += 4 + lens[i];
    }

    // Allocate buffer
    let mut buf = vec![0; len];
    let mut pos = 0;

    // Set version and argc
    buf[pos] = ((AMP_VERSION << 4) | (argv.len() as i16)) as u8;
    pos += 1;

    // Encode arguments
    for (i, arg) in argv.iter().enumerate() {
        let arg_len = lens[i] as u32;
        Amp::write_u32_be(&mut buf, pos, arg_len);
        pos += 4;

        buf[pos..pos + arg_len as usize].copy_from_slice(arg.as_bytes());
        pos += arg_len as usize;
    }

    String::from_utf8(buf).unwrap_or_else(|_| "".to_string())
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to safe Rust practices. It uses `Vec<u8>` instead of `String` for the `buf` field in `Amp` to handle binary data correctly, and it includes helper methods for reading and writing big-endian u32 numbers. The `amp_encode` function constructs the encoded message as a `String` by first creating a `Vec<u8>` and then converting it to a `String`.