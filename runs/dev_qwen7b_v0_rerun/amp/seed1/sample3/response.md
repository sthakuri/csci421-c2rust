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
        self.version = (buf[0] >> 4) as i16;
        self.argc = (buf[0] & 0xF) as i16;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let len = self.read_u32_be();
        let arg = &self.buf[..len as usize];
        self.buf.drain(..len as usize);
        std::str::from_utf8(arg).unwrap_or("")
    }
}

fn read_u32_be(buf: &[u8]) -> u32 {
    (buf[0] as u32) << 24
        | (buf[1] as u32) << 16
        | (buf[2] as u32) << 8
        | buf[3] as u32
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
    let mut lens = Vec::with_capacity(argv.len());

    // Calculate total length
    for arg in argv.iter() {
        len += 4 + arg.len();
        lens.push(arg.len());
    }

    // Allocate buffer
    let mut buf = vec![0; len];
    let mut pos = 0;

    // Version and argc
    buf[pos] = AMP_VERSION << 4 | argv.len() as u8;
    pos += 1;

    // Encode each argument
    for &arg in argv.iter() {
        let arg_len = arg.len();
        write_u32_be(&mut buf[pos..pos + 4], arg_len as u32);
        pos += 4;
        buf[pos..pos + arg_len].copy_from_slice(arg.as_bytes());
        pos += arg_len;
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

This Rust implementation follows the C code behavior while adhering to Rust's safety rules. The `Amp` struct is used to represent the message, and methods are provided to decode and encode messages. The `amp_encode` function converts a vector of string slices into a byte vector, and the `decode` and `decode_arg` methods handle decoding the message accordingly. The `read_u32_be` and `write_u32_be` helper functions are used for reading and writing big-endian 32-bit integers.