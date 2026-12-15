Certainly! To address the issue, we need to make the `cursor` field public or provide a way to construct an `Amp` instance without needing to set the `cursor` directly. Given the constraints, we'll provide a constructor method for `Amp` and keep the `cursor` field private.

Here is the corrected implementation:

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
    /// Cursor position in the buffer.
    cursor: usize,
}

impl Amp {
    /// Creates a new Amp instance.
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
        self.argc = (bytes[0] & 0x0F) as i16;
        self.buf = buf.to_string();
        self.cursor = 1;
    }
    
    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        if self.cursor >= self.buf.len() {
            return "";
        }

        let bytes = self.buf.as_bytes();
        let len = read_u32_be(&bytes[self.cursor..]);
        self.cursor += 4;

        if self.cursor + len as usize > self.buf.len() {
            return "";
        }

        let arg = &self.buf[self.cursor..self.cursor + len as usize];
        self.cursor += len as usize;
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
    let mut lens = Vec::new();

    // Calculate total length
    for arg in argv {
        len += 4;
        let arg_len = arg.len();
        lens.push(arg_len);
        len += arg_len;
    }

    // Create buffer
    let mut buf = vec![0u8; len];
    let mut cursor = 0;

    // Set version and argc
    buf[cursor] = ((AMP_VERSION << 4) | (argv.len() as i16 & 0x0F)) as u8;
    cursor += 1;

    // Encode arguments
    for (arg, &arg_len) in argv.iter().zip(lens.iter()) {
        write_u32_be(&mut buf[cursor..], arg_len as u32);
        cursor += 4;
        buf[cursor..cursor + arg_len].copy_from_slice(arg.as_bytes());
        cursor += arg_len;
    }

    String::from_utf8(buf).unwrap_or_else(|_| String::new())
}

/// Read a u32 in big-endian format from the given buffer.
fn read_u32_be(buf: &[u8]) -> u32 {
    ((buf[0] as u32) << 24) |
    ((buf[1] as u32) << 16) |
    ((buf[2] as u32) << 8) |
    (buf[3] as u32)
}

/// Write a u32 in big-endian format to the given buffer.
fn write_u32_be(buf: &mut [u8], n: u32) {
    buf[0] = (n >> 24) as u8;
    buf[1] = (n >> 16) as u8;
    buf[2] = (n >> 8) as u8;
    buf[3] = n as u8;
}
```

This version includes a `new` method to create an `Amp` instance, which avoids the error related to the private `cursor` field. The rest of the implementation remains consistent with the original C code behavior.