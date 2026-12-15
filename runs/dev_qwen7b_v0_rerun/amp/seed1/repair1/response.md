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
        self.version = ((buf[0] as i16) >> 4) & 0xf;
        self.argc = (buf[0] as i16) & 0xf;
        self.buf = buf[1..].to_vec();
    }

    /// Decodes and returns the next argument from the message.
    ///
    /// # Returns
    ///
    /// A string slice representing the next decoded argument.
    pub fn decode_arg(&mut self) -> &str {
        let len = u32::from_le_bytes([self.buf[0], self.buf[1], self.buf[2], self.buf[3]]);
        let arg = &self.buf[4..4 + len as usize];
        let arg_str = std::str::from_utf8(arg).unwrap();
        self.buf = self.buf[4 + len as usize..].to_vec();
        arg_str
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
    let mut len: usize = 1;
    let lens: Vec<usize> = argv.iter().map(|s| {
        len += 4;
        s.len()
    }).collect();

    for l in lens.iter() {
        len += l;
    }

    let mut buf = vec![0; len];
    buf[0] = (AMP_VERSION as u8) << 4 | argv.len() as u8;

    let mut offset = 1;
    for arg in argv.iter() {
        let arg_len = arg.len();
        buf[offset..offset + 4].copy_from_slice(&arg_len.to_le_bytes());
        offset += 4;
        buf[offset..offset + arg_len].copy_from_slice(arg.as_bytes());
        offset += arg_len;
    }

    buf
}
```

### FILE: src/lib.rs
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_amp_encode_decode() {
        let args = vec!["hello", "world", "rust"];
        let encoded = amp_encode(&args);
        let mut amp = Amp { version: 0, argc: 0, buf: encoded };
        amp.decode(&encoded);

        assert_eq!(amp.version, AMP_VERSION);
        assert_eq!(amp.argc, args.len() as i16);

        for (i, arg) in args.iter().enumerate() {
            assert_eq!(amp.decode_arg(), *arg);
        }
    }
}
```

This should fix the compilation errors and make the code work as expected.