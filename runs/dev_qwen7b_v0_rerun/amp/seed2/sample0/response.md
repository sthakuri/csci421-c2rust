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
        self.argc = buf[0] as i16 & 0xF;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A `Result<String, &'static str>` representing the next decoded argument or an error.
    pub fn decode_arg(&mut self) -> Result<String, &'static str> {
        if self.buf.len() < 5 {
            return Err("Buffer too small");
        }

        let len = ((self.buf[1] as u32) << 24)
            | ((self.buf[2] as u32) << 16)
            | ((self.buf[3] as u32) << 8)
            | (self.buf[4] as u32);

        if self.buf.len() < 5 + len as usize {
            return Err("Buffer too small");
        }

        let arg = std::str::from_utf8(&self.buf[5..5 + len as usize])
            .map_err(|_| "Invalid UTF-8 sequence")?;
        self.buf = self.buf[5 + len as usize..].to_vec();

        Ok(arg.to_string())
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
    let mut lens = vec![];

    // Calculate total length
    for arg in argv {
        len += 4;
        lens.push(arg.len() as u32);
        len += lens.last().unwrap();
    }

    // Allocate buffer
    let mut buf = vec![0; len as usize];
    let mut ptr = 0;

    // Version and argc
    buf[ptr] = (AMP_VERSION << 4) | argv.len() as u8;
    ptr += 1;

    // Encode arguments
    for arg in argv {
        let arg_len = lens.pop().unwrap();
        write_u32_be(&mut buf[ptr..ptr + 4], arg_len);
        ptr += 4;
        buf[ptr..ptr + arg_len as usize].copy_from_slice(arg.as_bytes());
        ptr += arg_len as usize;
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

This Rust implementation follows the C behavior while ensuring safety and adhering to the Rust language's rules. The `Amp` struct is used to represent the message, and methods are provided to decode and encode messages. The `write_u32_be` function is a helper function used to write a 32-bit unsigned integer in big-endian format to a mutable byte slice.