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
pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let start = byte_index.min(ustr.byte_len);
    let end = (start + byte_len).min(ustr.byte_len);

    // Check if both start and end are at UTF-8 character boundaries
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
            let bytes = uchar.str.as_bytes();
            ((bytes[0] as u32 & 0b00011111) << 6) | (bytes[1] as u32 & 0b00111111)
        }
        3 => {
            let bytes = uchar.str.as_bytes();
            ((bytes[0] as u32 & 0b00001111) << 12) | ((bytes[1] as u32 & 0b00111111) << 6) | (bytes[2] as u32 & 0b00111111)
        }
        4 => {
            let bytes = uchar.str.as_bytes();
            ((bytes[0] as u32 & 0b00000111) << 18) | ((bytes[1] as u32 & 0b00111111) << 12) | ((bytes[2] as u32 & 0b00111111) << 6) | (bytes[3] as u32 & 0b00111111)
        }
        _ => 0,
    }
}

pub fn free_owned_utf8_string(_owned_str: &mut OwnedUtf8String) {
    // In Rust, memory management is handled automatically, so we don't need to explicitly free the string.
    // However, we can clear it if needed.
    _owned_str.str.clear();
    _owned_str.byte_len = 0;
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut iter = make_utf8_char_iter(ustr);
    let mut count = 0;
    while next_utf8_char(&mut iter).byte_len > 0 {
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
        return Utf8CharValidity {
            valid: false,
            next_offset: offset,
        };
    }

    let first_byte = bytes[offset];

    // Single-byte UTF-8 character has the form 0xxxxxxx
    if first_byte & 0b10000000 == 0b00000000 {
        return Utf8CharValidity {
            valid: true,
            next_offset: offset + 1,
        };
    }

    // Two-byte UTF-8 character has the form 110xxxxx 10xxxxxx
    if (first_byte & 0b11100000) == 0b11000000 && offset + 1 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 {
        // Check for overlong encoding
        if (first_byte & 0b00011111) < 0b00000010 {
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

    // Three-byte UTF-8 character has the form 1110xxxx 10xxxxxx 10xxxxxx
    if (first_byte & 0b11110000) == 0b11100000 && offset + 2 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 {
        // Check for overlong encoding
        if (first_byte & 0b00001111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00100000 {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }
        // Reject UTF-16 surrogates
        if first_byte == 0b11101101 && bytes[offset + 1] >= 0b10100000 && bytes[offset + 1] <= 0b10111111 {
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

    // Four-byte UTF-8 character has the form 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx
    if (first_byte & 0b11111000) == 0b11110000 && offset + 3 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 && (bytes[offset + 3] & 0b11000000) == 0b10000000 {
        // Check for overlong encoding
        if (first_byte & 0b00000111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00010000 {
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
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String {
            str: String::from_utf8_lossy(bytes[..validity.valid_upto].to_vec()).to_string(),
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
    let byte = bytes[offset];
    byte & 0b10000000 == 0b00000000 || byte & 0b11000000 == 0b11000000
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
            str: "".to_string(),
            byte_len: 0,
        };
    }

    let bytes = iter.str.as_bytes();
    let char_validity = validate_utf8_char(bytes, iter.pos);

    if char_validity.valid {
        let start = iter.pos;
        iter.pos = char_validity.next_offset;
        Utf8Char {
            str: iter.str[start..iter.pos].to_string(),
            byte_len: (iter.pos - start) as u8,
        }
    } else {
        iter.pos += 1;
        Utf8Char {
            str: "".to_string(),
            byte_len: 0,
        }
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
            // Insert the UTF-8 bytes for U+FFFD (�)
            buffer.extend_from_slice(&[0xEF, 0xBF, 0xBD]);
            offset += 1;
        }
    }

    OwnedUtf8String {
        str: String::from_utf8_lossy(&buffer).to_string(),
        byte_len: buffer.len(),
    }
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    let mut ch = next_utf8_char(&mut iter);
    let mut index = 0;

    while ch.byte_len != 0 && index < char_index {
        ch = next_utf8_char(&mut iter);
        index += 1;
    }

    if ch.byte_len == 0 {
        Utf8Char {
            str: "".to_string(),
            byte_len: 0,
        }
    } else {
        ch
    }
}
```

This translation maintains the functionality of the original C code while adhering to Rust's safety guarantees and idioms. Each function is implemented to behave identically to its C counterpart, ensuring that the behavior of the program remains consistent.