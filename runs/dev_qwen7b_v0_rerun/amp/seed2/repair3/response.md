The error you're encountering arises because you're borrowing `self.buf` both immutably and mutably within the same scope. To fix this, we need to ensure that the mutable borrow does not overlap with any immutable borrows. We can achieve this by copying the relevant parts of the buffer into a new vector before draining the buffer.

Here's the corrected Rust code:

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

        // Copy the argument part to a new vector
        let arg_buf = self.buf[5..5 + len as usize].to_vec();

        // Drain the buffer up to the end of the current argument
        self.buf.drain(..=5 + len as usize);

        Ok(arg_buf.into_iter().collect())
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
    buf[ptr] = (AMP_VERSION << 4) as u8 | argv.len() as u8;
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

This should resolve the borrowing issue and allow your code to compile successfully.