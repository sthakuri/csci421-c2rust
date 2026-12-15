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
    /// * `buf` - A byte slice containing the encoded message.
    pub fn decode(&mut self, buf: &[u8]) {
        if buf.len() < 1 {
            panic!("Buffer is too short to decode");
        }
        self.version = (buf[0] >> 4) as i16;
        self.argc = (buf[0] & 0x0f) as i16;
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
            panic!("Buffer is too short to decode argument length");
        }
        let len = read_u32_be(&self.buf[self.current_pos..]);
        self.current_pos += 4;

        if self.current_pos + len as usize > self.buf.len() {
            panic!("Buffer is too short to decode argument data");
        }
        let arg = &self.buf[self.current_pos..self.current_pos + len as usize];
        self.current_pos += len as usize;
        std::str::from_utf8(arg).expect("Argument is not valid UTF-8")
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
    let mut lengths = vec![0; argv.len()];

    // Calculate total length and individual argument lengths
    for (i, arg) in argv.iter().enumerate() {
        lengths[i] = arg.len();
        len += 4 + lengths[i];
    }

    // Create buffer
    let mut buf = vec![0; len];
    buf[0] = ((AMP_VERSION << 4) | (argv.len() as u8)) as u8;

    // Encode arguments
    let mut pos = 1;
    for (arg, &length) in argv.iter().zip(lengths.iter()) {
        write_u32_be(&mut buf[pos..], length as u32);
        pos += 4;
        buf[pos..pos + length].copy_from_slice(arg.as_bytes());
        pos += length;
    }

    String::from_utf8(buf).expect("Encoded message is not valid UTF-8")
}

// Helper function to read a u32 in big-endian format
fn read_u32_be(buf: &[u8]) -> u32 {
    assert!(buf.len() >= 4);
    ((buf[0] as u32) << 24) |
    ((buf[1] as u32) << 16) |
    ((buf[2] as u32) << 8) |
    (buf[3] as u32)
}

// Helper function to write a u32 in big-endian format
fn write_u32_be(buf: &mut [u8], n: u32) {
    assert!(buf.len() >= 4);
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```

This Rust implementation mirrors the behavior of the original C code while adhering to Rust's safety guarantees and idioms. It uses `Vec<u8>` instead of raw pointers for memory management, ensuring that all memory operations are safe and managed by Rust's ownership system.