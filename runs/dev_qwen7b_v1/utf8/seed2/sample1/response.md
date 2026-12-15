### FILE: src/utf8.rs
```rust
// Import necessary modules
use std::convert::TryFrom;

// Struct Definitions
#[derive(Debug, Clone, PartialEq)]
pub struct Utf8Validity {
    pub valid: bool,
    pub valid_upto: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OwnedUtf8String {
    pub str: String,
    pub byte_len: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Utf8Char {
    pub str: String,
    pub byte_len: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Utf8CharValidity {
    pub valid: bool,
    pub next_offset: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Utf8String {
    pub str: String,
    pub byte_len: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Utf8CharIter {
    pub str: Vec<u8>,
    pub pos: usize,
}

// Function Definitions
impl Utf8String {
    pub fn new(str: String) -> Self {
        let byte_len = str.len();
        Self { str, byte_len }
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.str.as_bytes()
    }
}

impl OwnedUtf8String {
    pub fn new(str: String) -> Self {
        let byte_len = str.len();
        Self { str, byte_len }
    }

    pub fn into_inner(self) -> String {
        self.str
    }
}

impl Utf8CharIter {
    pub fn new(str: impl Into<Vec<u8>>) -> Self {
        let str_vec: Vec<u8> = str.into();
        Self { str: str_vec, pos: 0 }
    }

    pub fn next(&mut self) -> Option<Utf8Char> {
        if self.pos >= self.str.len() {
            None
        } else {
            let mut iter = self.str[self.pos..].iter().enumerate();
            let (i, first_byte) = iter.next()?;
            let byte_len = match first_byte {
                b if *first_byte & 0b10000000 == 0 => 1,
                b if *first_byte & 0b11100000 == 0b11000000 => 2,
                b if *first_byte & 0b11110000 == 0b11110000 => 3,
                b if *first_byte & 0b11111000 == 0b11111000 => 4,
                _ => return None,
            };
            self.pos += byte_len;
            Some(Utf8Char {
                str: self.str[i..i + byte_len].to_vec(),
                byte_len: byte_len as u8,
            })
        }
    }
}

impl From<OwnedUtf8String> for Utf8String {
    fn from(owned_str: OwnedUtf8String) -> Self {
        Self::new(owned_str.into_inner())
    }
}

fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let str_bytes = ustr.as_bytes();
    let start = usize::min(byte_index, str_bytes.len());
    let end = usize::min(start + byte_len, str_bytes.len());

    if is_utf8_char_boundary(&str_bytes[start..end]) {
        Utf8String::new(String::from_utf8_lossy(&str_bytes[start..end]).into_owned())
    } else {
        Utf8String::new(String::from(""))
    }
}

fn unicode_code_point(uchar: Utf8Char) -> u32 {
    let bytes = &uchar.str[..];
    match bytes.len() {
        1 => u32::from(bytes[0] & 0b01111111),
        2 => ((u32::from(bytes[0] & 0b00011111) << 6) | (u32::from(bytes[1] & 0b00111111))) as u32,
        3 => ((u32::from(bytes[0] & 0b00001111) << 12)
            | (u32::from(bytes[1] & 0b00111111) << 6)
            | (u32::from(bytes[2] & 0b00111111))) as u32,
        4 => ((u32::from(bytes[0] & 0b00000111) << 18)
            | (u32::from(bytes[1] & 0b00111111) << 12)
            | (u32::from(bytes[2] & 0b00111111) << 6)
            | (u32::from(bytes[3] & 0b00111111))) as u32,
        _ => 0,
    }
}

fn free_owned_utf8_string(_owned_str: &mut OwnedUtf8String) {
    // No-op in Rust since strings are managed by the garbage collector
}

fn utf8_char_count(ustr: Utf8String) -> usize {
    let str_bytes = ustr.as_bytes();
    let mut count = 0;
    let mut i = 0;

    while i < str_bytes.len() {
        if is_utf8_char_boundary(&str_bytes[i..]) {
            count += 1;
            i += 1;
        } else {
            i += 1;
        }
    }

    count
}

fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter::new(ustr.str)
}

fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    let byte = bytes.get(offset).copied().unwrap_or(b'\0');
    if byte & 0b10000000 == 0 {
        Utf8CharValidity { valid: true, next_offset: offset + 1 }
    } else if byte & 0b11100000 == 0b11000000 {
        if offset + 1 < bytes.len() && bytes[offset + 1] & 0b11000000 == 0b10000000 {
            if offset + 1 == bytes.len() - 1 {
                Utf8CharValidity { valid: false, next_offset: offset }
            } else if bytes[offset + 2] & 0b11000000 != 0b10000000 {
                Utf8CharValidity { valid: false, next_offset: offset }
            } else {
                Utf8CharValidity { valid: true, next_offset: offset + 3 }
            }
        } else {
            Utf8CharValidity { valid: false, next_offset: offset }
        }
    } else if byte & 0b11110000 == 0b11110000 {
        if offset + 2 < bytes.len() && bytes[offset + 1] & 0b11000000 == 0b10000000 && bytes[offset + 2] & 0b11000000 == 0b10000000 {
            if offset + 2 == bytes.len() - 1 {
                Utf8CharValidity { valid: false, next_offset: offset }
            } else if bytes[offset + 3] & 0b11000000 != 0b10000000 {
                Utf8CharValidity { valid: false, next_offset: offset }
            } else {
                Utf8CharValidity { valid: true, next_offset: offset + 4 }
            }
        } else {
            Utf8CharValidity { valid: false, next_offset: offset }
        }
    } else {
        Utf8CharValidity { valid: false, next_offset: offset }
    }
}

fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            offset = char_validity.next_offset;
        } else {
            return Utf8Validity { valid: false, valid_upto: offset };
        }
    }
    Utf8Validity { valid: true, valid_upto: offset }
}

fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    bytes.first().map_or(true, |&b| b <= 0b01111111 || b >= 0b11000000)
}

fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String::from(owned_str.clone())
}

fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    iter.next().unwrap_or(Utf8Char {
        str: String::from("\0"),
        byte_len: 0,
    })
}

fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let str = String::from_utf8_lossy(bytes).into_owned();
    Utf8String::new(str)
}

fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let str = String::from_utf8_lossy(bytes).into_owned();
    OwnedUtf8String::new(str)
}

fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    for _ in 0..char_index {
        if iter.next().is_none() {
            return Utf8Char {
                str: String::from("\0"),
                byte_len: 0,
            };
        }
    }
    iter.next().unwrap_or(Utf8Char {
        str: String::from("\0"),
        byte_len: 0,
    })
}
```