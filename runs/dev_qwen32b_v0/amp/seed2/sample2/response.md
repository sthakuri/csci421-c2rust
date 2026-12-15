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
    pos: usize,
}

impl Amp {
    /// Creates a new Amp message with an empty buffer.
    pub fn new() -> Self {
        Amp {
            version: 0,
            argc: 0,
            buf: Vec::new(),
            pos: 0,
        }
    }

    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A byte slice containing the encoded message.
    pub fn decode(&mut self, buf: &[u8]) {
        if buf.len() == 0 {
            return;
        }
        self.version = (buf[0] >> 4) as i16;
        self.argc = (buf[0] & 0xf) as i16;
        self.buf = buf.to_vec();
        self.pos = 1;
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> Option<String> {
        if self.pos >= self.buf.len() {
            return None;
        }

        let len = self.read_u32_be(&self.buf[self.pos..]);
        self.pos += 4;

        if self.pos + len as usize > self.buf.len() {
            return None;
        }

        let arg = String::from_utf8_lossy(&self.buf[self.pos..self.pos + len as usize]).to_string();
        self.pos += len as usize;
        Some(arg)
    }

    /// Reads a u32 in big-endian format from the given buffer.
    fn read_u32_be(&self, buf: &[u8]) -> u32 {
        ((buf[0] as u32) << 24) |
        ((buf[1] as u32) << 16) |
        ((buf[2] as u32) << 8) |
        (buf[3] as u32)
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
    let mut lengths = Vec::with_capacity(argv.len());

    // Calculate total length
    for arg in argv {
        let l = arg.len();
        len += 4 + l;
        lengths.push(l);
    }

    // Create buffer
    let mut buf = vec![0; len];
    buf[0] = (AMP_VERSION << 4) as u8 | (argv.len() as u8 & 0xf);

    // Encode arguments
    let mut pos = 1;
    for (arg, &l) in argv.iter().zip(lengths.iter()) {
        write_u32_be(&mut buf[pos..], l as u32);
        pos += 4;
        buf[pos..pos + l].copy_from_slice(arg.as_bytes());
        pos += l;
    }

    String::from_utf8(buf).unwrap_or_else(|_| String::new())
}

/// Writes a u32 in big-endian format to the given buffer.
fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24 & 0xff) as u8;
    buf[1] = (n >> 16 & 0xff) as u8;
    buf[2] = (n >> 8 & 0xff) as u8;
    buf[3] = (n & 0xff) as u8;
}
```

This Rust implementation mirrors the behavior of the original C code while adhering to Rust's safety guarantees and idioms. It uses a `Vec<u8>` for the buffer to avoid manual memory management and provides methods to encode and decode messages according to the specified protocol.