To fix the compilation error, we need to make the `cursor` field public or provide a way to construct the `Amp` struct without needing to set it manually. Since `cursor` is an internal detail used for decoding arguments, it's better to keep it private and provide a constructor method for `Amp`.

Here is the corrected version of the `amp.rs` file:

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
    /// Cursor for decoding arguments.
    cursor: usize,
}

impl Amp {
    /// Creates a new `Amp` instance.
    pub fn new() -> Self {
        Amp {
            version: 0,
            argc: 0,
            buf: String::new(),
            cursor: 0,
        }
    }

    /// Decodes the given buffer into this message.
    ///
    /// # Arguments
    ///
    /// * `buf` - A string slice containing the encoded message.
    pub fn decode(&mut self, buf: &str) {
        let bytes = buf.as_bytes();
        self.version = (bytes[0] >> 4) as i16;
        self.argc = (bytes[0] & 0xf) as i16;
        self.buf = buf[1..].to_string();
        self.cursor = 0;
    }
    
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let bytes = self.buf[self.cursor..].as_bytes();
        if bytes.len() < 4 {
            return "";
        }
        let len = read_u32_be(&bytes[..4]) as usize;
        self.cursor += 4;
        if self.cursor + len > self.buf.len() {
            return "";
        }
        let arg = &self.buf[self.cursor..self.cursor + len];
        self.cursor += len;
        arg
    }
}

/// Reads a 32-bit big-endian integer from the given buffer.
fn read_u32_be(buf: &[u8]) -> u32 {
    ((buf[0] as u32) << 24) |
    ((buf[1] as u32) << 16) |
    ((buf[2] as u32) << 8) |
    (buf[3] as u32)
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
        let arg_len = arg.len();
        len += 4 + arg_len;
        lengths.push(arg_len);
    }

    // Create buffer
    let mut buf = vec![0; len];
    buf[0] = ((AMP_VERSION as u8) << 4) | (argv.len() as u8);

    // Encode arguments
    let mut offset = 1;
    for (&arg_len, arg) in lengths.iter().zip(argv) {
        write_u32_be(&mut buf[offset..], arg_len as u32);
        offset += 4;
        buf[offset..offset + arg_len].copy_from_slice(arg.as_bytes());
        offset += arg_len;
    }

    String::from_utf8(buf).unwrap_or_else(|_| String::new())
}

/// Writes a 32-bit big-endian integer to the given buffer.
fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```

This version includes a `new` constructor method for `Amp`, which initializes all fields appropriately. This should resolve the compilation error related to struct initialization.