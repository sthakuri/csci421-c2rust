Certainly! The issue arises because `String::from_utf8` takes ownership of the `Vec<u8>` buffer, so you cannot use `buffer.len()` afterward. To fix this, we need to clone the buffer before converting it to a `String` or store the length before the conversion. Here is the corrected version:

### FILE: src/utf8.rs
```rust
// Import necessary modules
use std::cmp;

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
pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let start = cmp::min(byte_index, ustr.byte_len);
    let end = cmp::min(start + byte_len, ustr.byte_len);

    if is_utf8_char_boundary(ustr.str.as_bytes(), start) && is_utf8_char_boundary(ustr.str.as_bytes(), end) {
        Utf8String {
            str: ustr.str[start..end].to_string(),
            byte_len: end - start,
        }
    } else {
        Utf8String {
            str: "".to_string(),
            byte_len: 0,
        }
    }
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    match uchar.byte_len {
        1 => uchar.str.as_bytes()[0] as u32 & 0b01111111,
        2 => {
            ((uchar.str.as_bytes()[0] as u32 & 0b00011111) << 6) |
            (uchar.str.as_bytes()[1] as u32 & 0b00111111)
        },
        3 => {
            ((uchar.str.as_bytes()[0] as u32 & 0b00001111) << 12) |
            ((uchar.str.as_bytes()[1] as u32 & 0b00111111) << 6) |
            (uchar.str.as_bytes()[2] as u32 & 0b00111111)
        },
        4 => {
            ((uchar.str.as_bytes()[0] as u32 & 0b00000111) << 18) |
            ((uchar.str.as_bytes()[1] as u32 & 0b00111111) << 12) |
            ((uchar.str.as_bytes()[2] as u32 & 0b00111111) << 6) |
            (uchar.str.as_bytes()[3] as u32 & 0b00111111)
        },
        _ => 0,
    }
}

pub fn free_owned_utf8_string(_owned_str: &mut OwnedUtf8String) {
    _owned_str.str.clear();
    _owned_str.byte_len = 0;
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut iter = make_utf8_char_iter(ustr);
    while next_utf8_char(&mut iter).is_some() {
        count += 1;
    }
    count
}

pub fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter {
        str: ustr.str,
        pos: 0,
    }
}

pub fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    if offset >= bytes.len() {
        return Utf8CharValidity { valid: false, next_offset: offset };
    }

    if bytes[offset] & 0b10000000 == 0 {
        return Utf8CharValidity { valid: true, next_offset: offset + 1 };
    }

    if offset + 1 >= bytes.len() {
        return Utf8CharValidity { valid: false, next_offset: offset };
    }

    if (bytes[offset] & 0b11100000 == 0b11000000) && (bytes[offset + 1] & 0b11000000 == 0b10000000) {
        if (bytes[offset] & 0b00011111) < 0b00000010 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        return Utf8CharValidity { valid: true, next_offset: offset + 2 };
    }

    if offset + 2 >= bytes.len() {
        return Utf8CharValidity { valid: false, next_offset: offset };
    }

    if (bytes[offset] & 0b11110000 == 0b11100000) &&
       (bytes[offset + 1] & 0b11000000 == 0b10000000) &&
       (bytes[offset + 2] & 0b11000000 == 0b10000000) {
        if (bytes[offset] & 0b00001111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00100000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        if bytes[offset] == 0b11101101 && bytes[offset + 1] >= 0b10100000 && bytes[offset + 1] <= 0b10111111 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        return Utf8CharValidity { valid: true, next_offset: offset + 3 };
    }

    if offset + 3 >= bytes.len() {
        return Utf8CharValidity { valid: false, next_offset: offset };
    }

    if (bytes[offset] & 0b11111000 == 0b11110000) &&
       (bytes[offset + 1] & 0b11000000 == 0b10000000) &&
       (bytes[offset + 2] & 0b11000000 == 0b10000000) &&
       (bytes[offset + 3] & 0b11000000 == 0b10000000) {
        if (bytes[offset] & 0b00000111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00010000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        return Utf8CharValidity { valid: true, next_offset: offset + 4 };
    }

    Utf8CharValidity { valid: false, next_offset: offset }
}

pub fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String {
            str: String::from_utf8(bytes[..validity.valid_upto].to_vec()).unwrap(),
            byte_len: validity.valid_upto,
        }
    } else {
        Utf8String {
            str: "".to_string(),
            byte_len: 0,
        }
    }
}

pub fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            offset = char_validity.next_offset;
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

pub fn is_utf8_char_boundary(bytes: &[u8], offset: usize) -> bool {
    if offset >= bytes.len() {
        return false;
    }
    bytes[offset] & 0b10000000 == 0 || bytes[offset] & 0b11000000 == 0b11000000
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Option<Utf8Char> {
    if iter.pos >= iter.str.len() {
        return None;
    }

    let char_validity = validate_utf8_char(iter.str.as_bytes(), iter.pos);
    if char_validity.valid {
        let byte_len = char_validity.next_offset - iter.pos;
        let result = Utf8Char {
            str: iter.str[iter.pos..iter.pos + byte_len].to_string(),
            byte_len: byte_len as u8,
        };
        iter.pos = char_validity.next_offset;
        Some(result)
    } else {
        iter.pos += 1;
        None
    }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut buffer = Vec::new();
    let mut offset = 0;

    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            buffer.extend_from_slice(&bytes[offset..char_validity.next_offset]);
            offset = char_validity.next_offset;
        } else {
            buffer.extend_from_slice(&[0xEF, 0xBF, 0xBD]); // U+FFFD in UTF-8
            offset += 1;
        }
    }

    let byte_len = buffer.len();
    OwnedUtf8String {
        str: String::from_utf8(buffer).unwrap(),
        byte_len,
    }
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Option<Utf8Char> {
    let mut iter = make_utf8_char_iter(ustr);
    let mut current_index = 0;

    while let Some(ch) = next_utf8_char(&mut iter) {
        if current_index == char_index {
            return Some(ch);
        }
        current_index += 1;
    }

    None
}
```

This should resolve the compilation error and maintain the intended functionality.