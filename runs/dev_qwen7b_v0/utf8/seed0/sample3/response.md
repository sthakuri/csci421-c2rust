Here is the complete Rust implementation for the provided C code:

### FILE: src/utf8.rs
```rust
// Import necessary modules
use std::convert::TryFrom;

// Struct Definitions
#[derive(Debug, Clone)]
pub struct Utf8Validity {
    pub valid: bool,
    pub valid_upto: usize,
}

#[derive(Debug, Clone)]
pub struct OwnedUtf8String {
    pub str: String,
    pub byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8Char {
    pub str: String,
    pub byte_len: u8,
}

#[derive(Debug, Clone)]
pub struct Utf8CharValidity {
    pub valid: bool,
    pub next_offset: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8String {
    pub str: String,
    pub byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8CharIter {
    pub str: String,
}

// Function Definitions
impl Utf8String {
    pub fn new(s: &str) -> Self {
        Utf8String {
            str: s.to_string(),
            byte_len: s.len(),
        }
    }
}

impl Utf8CharIter {
    pub fn new(ustr: &Utf8String) -> Self {
        Utf8CharIter {
            str: ustr.str.clone(),
        }
    }
}

pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let mut result = ustr.str.clone();
    result.truncate(byte_index + byte_len);
    Utf8String::new(&result)
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    let bytes: Vec<u8> = uchar.str.as_bytes().to_vec();
    match bytes.len() {
        1 => u32::from(bytes[0]),
        2 => u32::from(bytes[0] & 0b00011111) << 6 | u32::from(bytes[1] & 0b00111111),
        3 => u32::from(bytes[0] & 0b00001111) << 12 | u32::from(bytes[1] & 0b00111111) << 6 | u32::from(bytes[2] & 0b00111111),
        4 => u32::from(bytes[0] & 0b00000111) << 18 | u32::from(bytes[1] & 0b00111111) << 12 | u32::from(bytes[2] & 0b00111111) << 6 | u32::from(bytes[3] & 0b00111111),
        _ => 0,
    }
}

pub fn free_owned_utf8_string(_owned_str: &mut OwnedUtf8String) {
    // In Rust, we don't need to manually free memory like in C
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut iter = Utf8CharIter::new(&ustr);
    while next_utf8_char(&mut iter).byte_len > 0 {
        count += 1;
    }
    count
}

impl OwnedUtf8String {
    pub fn new(s: &str) -> Self {
        OwnedUtf8String {
            str: s.to_string(),
            byte_len: s.len(),
        }
    }
}

pub fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    if offset >= bytes.len() {
        return Utf8CharValidity {
            valid: false,
            next_offset: offset,
        };
    }

    let first_byte = bytes[offset];

    if (first_byte & 0b10000000) == 0b00000000 {
        return Utf8CharValidity {
            valid: true,
            next_offset: offset + 1,
        };
    } else if (first_byte & 0b11100000) == 0b11000000 {
        if offset + 1 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 {
            let second_byte = bytes[offset + 1];
            if (first_byte & 0b00011111) >= 0b00000010 {
                return Utf8CharValidity {
                    valid: true,
                    next_offset: offset + 2,
                };
            } else if (first_byte & 0b00001111) == 0b00000000 && (second_byte & 0b00111111) >= 0b00100000 {
                return Utf8CharValidity {
                    valid: false,
                    next_offset: offset,
                };
            }
        }
    } else if (first_byte & 0b11110000) == 0b11100000 {
        if offset + 2 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 {
            let second_byte = bytes[offset + 1];
            let third_byte = bytes[offset + 2];
            if (first_byte & 0b00001111) == 0b00000000 && (second_byte & 0b00111111) < 0b00010000 {
                return Utf8CharValidity {
                    valid: true,
                    next_offset: offset + 3,
                };
            } else if (first_byte & 0b00000111) == 0b00000000 && (second_byte & 0b00111111) == 0b00000000 && (third_byte & 0b00111111) >= 0b00100000 {
                return Utf8CharValidity {
                    valid: false,
                    next_offset: offset,
                };
            }
        }
    } else if (first_byte & 0b11111000) == 0b11110000 {
        if offset + 3 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 && (bytes[offset + 3] & 0b11000000) == 0b10000000 {
            let second_byte = bytes[offset + 1];
            let third_byte = bytes[offset + 2];
            let fourth_byte = bytes[offset + 3];
            if (first_byte & 0b00000111) == 0b00000000 && (second_byte & 0b00111111) < 0b00010000 {
                return Utf8CharValidity {
                    valid: true,
                    next_offset: offset + 4,
                };
            } else if (first_byte & 0b00000000) == 0b00000000 && (second_byte & 0b00111111) == 0b00000000 && (third_byte & 0b00111111) == 0b00000000 && (fourth_byte & 0b00111111) >= 0b00100000 {
                return Utf8CharValidity {
                    valid: false,
                    next_offset: offset,
                };
            }
        }
    }

    Utf8CharValidity {
        valid: false,
        next_offset: offset,
    }
}

pub fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    if bytes.is_empty() {
        return Utf8Validity {
            valid: false,
            valid_upto: 0,
        };
    }

    let mut offset = 0;
    while offset < bytes.len() {
        let validity = validate_utf8_char(bytes, offset);
        if validity.valid {
            offset = validity.next_offset;
        } else {
            return Utf8Validity {
                valid: false,
                valid_upto: offset,
            };
        }
    }

    Utf8Validity {
        valid: true,
        valid_upto: offset,
    }
}

pub fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }

    let first_byte = bytes[0];
    (first_byte & 0b10000000) == 0b00000000 || (first_byte & 0b11100000) == 0b11000000
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String::new(&owned_str.str)
}

fn copy_until_char_boundary(dst: &mut String, src: &[u8], start: usize, end: usize) {
    let mut i = start;
    while i < end && (src[i] & 0b10000000) != 0b10000000 {
        dst.push(src[i] as char);
        i += 1;
    }
    if i < end {
        dst.push(src[i] as char);
    }
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.str.is_empty() {
        return Utf8Char {
            str: "".to_string(),
            byte_len: 0,
        };
    }

    let mut curr_boundary = iter.str.clone();
    iter.str.clear();

    let mut byte_len = 1;
    while !is_utf8_char_boundary(iter.str.as_bytes()) && !iter.str.is_empty() {
        let c = iter.str.chars().next().unwrap();
        byte_len += c.len_utf8();
        iter.str.remove(0..c.len_utf8());
    }

    let mut utf8_char_str = String::new();
    copy_until_char_boundary(&mut utf8_char_str, curr_boundary.as_bytes(), 0, byte_len);

    Utf8Char {
        str: utf8_char_str,
        byte_len: byte_len as u8,
    }
}

pub fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String::new(std::str::from_utf8(bytes).unwrap())
    } else {
        Utf8String::new("")
    }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    if bytes.is_empty() {
        return OwnedUtf8String::new("");
    }

    let mut buffer = String::with_capacity(bytes.len() * 3 + 1);
    let mut offset = 0;
    while offset < bytes.len() {
        let validity = validate_utf8_char(bytes, offset);
        if validity.valid {
            buffer.push_str(std::str::from_utf8(&bytes[offset..validity.next_offset]).unwrap());
            offset = validity.next_offset;
        } else {
            buffer.push('\u{FFFD}');
            offset += 1;
        }
    }

    OwnedUtf8String {
        str: buffer,
        byte_len: buffer.len(),
    }
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = Utf8CharIter::new(&ustr);
    for _ in 0..char_index {
        next_utf8_char(&mut iter);
    }
    next_utf8_char(&mut iter)
}
```

This Rust implementation should behave identically to the provided C code while adhering to the rules and constraints you've outlined.