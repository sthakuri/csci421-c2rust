### FILE: src/utf8.rs

```rust
// Import necessary modules
use std::str;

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
    pub pos: usize,
}

// Function Definitions
impl Utf8CharIter {
    pub fn new(ustr: Utf8String) -> Self {
        Utf8CharIter {
            str: ustr.str.clone(),
            pos: 0,
        }
    }
}

fn utf8_char_length(byte: u8) -> u8 {
    match byte >> 4 {
        0 | 1 | 2 | 3 => 1,
        4 | 5 | 6 => 2,
        7 => 3,
        _ => 4,
    }
}

pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let slice = &ustr.str[byte_index..];
    let mut valid_upto = 0;
    let mut chars_counted = 0;

    for i in 0..slice.len() {
        if chars_counted >= byte_len {
            break;
        }

        let char_len = utf8_char_length(slice.as_bytes()[i]);
        if i + char_len > slice.len() {
            break;
        }

        if !is_utf8_char_boundary(&slice[i..i + char_len]) {
            break;
        }

        valid_upto += char_len as usize;
        chars_counted += 1;
    }

    Utf8String {
        str: slice[..valid_upto].to_string(),
        byte_len: valid_upto,
    }
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    let bytes = uchar.str.as_bytes();
    match uchar.byte_len {
        1 => bytes[0] as u32 & 0b01111111,
        2 => ((bytes[0] & 0b00011111) as u32) << 6 | (bytes[1] & 0b00111111) as u32,
        3 => ((bytes[0] & 0b00001111) as u32) << 12 | ((bytes[1] & 0b00111111) as u32) << 6 | (bytes[2] & 0b00111111) as u32,
        4 => ((bytes[0] & 0b00000111) as u32) << 18 | ((bytes[1] & 0b00111111) as u32) << 12 | ((bytes[2] & 0b00111111) as u32) << 6 | (bytes[3] & 0b00111111) as u32,
        _ => 0, // unreachable
    }
}

pub fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.str.clear();
    owned_str.byte_len = 0;
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let bytes = ustr.str.as_bytes();
    let mut count = 0;
    let mut i = 0;

    while i < bytes.len() {
        let char_len = utf8_char_length(bytes[i]);
        i += char_len as usize;
        count += 1;
    }

    count
}

pub fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter::new(ustr)
}

pub fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    let byte = bytes[offset];

    if (byte & 0b10000000) == 0b00000000 {
        return Utf8CharValidity {
            valid: true,
            next_offset: offset + 1,
        };
    }

    if (byte & 0b11100000) == 0b11000000 {
        if offset + 1 >= bytes.len() || (bytes[offset + 1] & 0b11000000) != 0b10000000 {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }

        if (byte & 0b00011111) < 0b00000010 {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }

        return Utf8CharValidity {
            valid: true,
            next_offset: offset + 2,
        };
    }

    if (byte & 0b11110000) == 0b11100000 {
        if offset + 2 >= bytes.len() || (bytes[offset + 1] & 0b11000000) != 0b10000000 || (bytes[offset + 2] & 0b11000000) != 0b10000000 {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }

        if (byte & 0b00001111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00100000 {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }

        if (byte == 0b11101101 && bytes[offset + 1] >= 0b10100000 && bytes[offset + 1] <= 0b10111111) {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }

        return Utf8CharValidity {
            valid: true,
            next_offset: offset + 3,
        };
    }

    if (byte & 0b11111000) == 0b11110000 {
        if offset + 3 >= bytes.len() || (bytes[offset + 1] & 0b11000000) != 0b10000000 || (bytes[offset + 2] & 0b11000000) != 0b10000000 || (bytes[offset + 3] & 0b11000000) != 0b10000000 {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }

        if (byte & 0b00000111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00010000 {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }

        return Utf8CharValidity {
            valid: true,
            next_offset: offset + 4,
        };
    }

    Utf8CharValidity {
        valid: false,
        next_offset: offset,
    }
}

pub fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let mut valid_upto = 0;
    let mut i = 0;

    while i < bytes.len() {
        let char_len = utf8_char_length(bytes[i]);
        i += char_len as usize;
        valid_upto += 1;
    }

    Utf8String {
        str: String::from_utf8(bytes.to_vec()).unwrap_or_else(|_| "".into()),
        byte_len: valid_upto,
    }
}

pub fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    let mut offset = 0;
    let mut valid_upto = 0;

    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            offset = char_validity.next_offset;
            valid_upto += 1;
        } else {
            return Utf8Validity {
                valid: false,
                valid_upto,
            };
        }
    }

    Utf8Validity {
        valid: true,
        valid_upto,
    }
}

pub fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }

    let byte = bytes[0];
    (byte & 0b10000000) == 0b00000000 || (byte & 0b11000000) == 0b11000000
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.pos >= iter.str.len() {
        return Utf8Char {
            str: String::new(),
            byte_len: 0,
        };
    }

    let start = iter.pos;
    let mut end = start + 1;

    while end < iter.str.len() {
        if is_utf8_char_boundary(&iter.str[start..end]) {
            break;
        }
        end += 1;
    }

    let byte_len = end - start;
    let char_str = iter.str[start..end].to_string();

    iter.pos = end;

    Utf8Char {
        str: char_str,
        byte_len: byte_len as u8,
    }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut result = String::with_capacity(bytes.len() * 3);
    let mut offset = 0;

    while offset < bytes.len() {
        if is_utf8_char_boundary(&bytes[offset..=offset]) {
            result.push(char::from_u32(unicode_code_point(Utf8Char {
                str: bytes[offset..=offset].to_string(),
                byte_len: 1,
            })).unwrap());
            offset += 1;
        } else {
            result.push('\u{FFFD}');
            offset += 1;
        }
    }

    OwnedUtf8String {
        str: result,
        byte_len: result.len(),
    }
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    for _ in 0..char_index {
        next_utf8_char(&mut iter);
    }
    next_utf8_char(&mut iter)
}
```