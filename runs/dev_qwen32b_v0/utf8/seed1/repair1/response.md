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
    pub index: usize,
}

// Helper function to determine the length of a UTF-8 character at a given offset
fn utf8_char_length(bytes: &[u8], offset: usize) -> Option<u8> {
    let first_byte = bytes.get(offset)?;
    match first_byte {
        b if *b & 0b10000000 == 0 => Some(1),
        b if (*b & 0b11100000) == 0b11000000 => Some(2),
        b if (*b & 0b11110000) == 0b11100000 => Some(3),
        b if (*b & 0b11111000) == 0b11110000 => Some(4),
        _ => None,
    }
}

// Function Definitions
pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let mut start_index = cmp::min(byte_index, ustr.byte_len);
    let mut end_index = cmp::min(start_index + byte_len, ustr.byte_len);

    // Adjust start_index to the nearest UTF-8 character boundary
    while start_index > 0 && !is_utf8_char_boundary(&ustr.str.as_bytes()[start_index..]) {
        start_index -= 1;
    }

    // Adjust end_index to the nearest UTF-8 character boundary
    while end_index < ustr.byte_len && !is_utf8_char_boundary(&ustr.str.as_bytes()[end_index..]) {
        end_index += 1;
    }

    if start_index == end_index {
        Utf8String {
            str: String::new(),
            byte_len: 0,
        }
    } else {
        Utf8String {
            str: ustr.str[start_index..end_index].to_string(),
            byte_len: end_index - start_index,
        }
    }
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    let bytes = uchar.str.as_bytes();
    match bytes.len() {
        1 => bytes[0] as u32 & 0b01111111,
        2 => ((bytes[0] as u32 & 0b00011111) << 6) | (bytes[1] as u32 & 0b00111111),
        3 => ((bytes[0] as u32 & 0b00001111) << 12) | ((bytes[1] as u32 & 0b00111111) << 6) | (bytes[2] as u32 & 0b00111111),
        4 => ((bytes[0] as u32 & 0b00000111) << 18) | ((bytes[1] as u32 & 0b00111111) << 12) | ((bytes[2] as u32 & 0b00111111) << 6) | (bytes[3] as u32 & 0b00111111),
        _ => 0,
    }
}

pub fn free_owned_utf8_string(_owned_str: &mut OwnedUtf8String) {
    // In Rust, memory management is handled automatically, so we don't need to do anything here.
    // We just clear the string and reset the length.
    _owned_str.str.clear();
    _owned_str.byte_len = 0;
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut iter = make_utf8_char_iter(ustr);
    while next_utf8_char(&mut iter).byte_len != 0 {
        count += 1;
    }
    count
}

pub fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter {
        str: ustr.str,
        index: 0,
    }
}

pub fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    if offset >= bytes.len() {
        return Utf8CharValidity {
            valid: false,
            next_offset: offset,
        };
    }

    let char_len = utf8_char_length(bytes, offset);
    if char_len.is_none() {
        return Utf8CharValidity {
            valid: false,
            next_offset: offset,
        };
    }
    let char_len = char_len.unwrap();

    if offset + char_len as usize > bytes.len() {
        return Utf8CharValidity {
            valid: false,
            next_offset: offset,
        };
    }

    match char_len {
        1 => {
            if (bytes[offset] & 0b10000000) == 0 {
                return Utf8CharValidity {
                    valid: true,
                    next_offset: offset + 1,
                };
            }
        }
        2 => {
            if (bytes[offset] & 0b11100000) == 0b11000000
                && (bytes[offset + 1] & 0b11000000) == 0b10000000
            {
                if (bytes[offset] & 0b00011111) < 0b00000010 {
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
        }
        3 => {
            if (bytes[offset] & 0b11110000) == 0b11100000
                && (bytes[offset + 1] & 0b11000000) == 0b10000000
                && (bytes[offset + 2] & 0b11000000) == 0b10000000
            {
                if (bytes[offset] & 0b00001111) == 0b00000000
                    && (bytes[offset + 1] & 0b00111111) < 0b00100000
                {
                    return Utf8CharValidity {
                        valid: false,
                        next_offset: offset,
                    };
                }
                if bytes[offset] == 0b11101101
                    && bytes[offset + 1] >= 0b10100000
                    && bytes[offset + 1] <= 0b10111111
                {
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
        }
        4 => {
            if (bytes[offset] & 0b11111000) == 0b11110000
                && (bytes[offset + 1] & 0b11000000) == 0b10000000
                && (bytes[offset + 2] & 0b11000000) == 0b10000000
                && (bytes[offset + 3] & 0b11000000) == 0b10000000
            {
                if (bytes[offset] & 0b00000111) == 0b00000000
                    && (bytes[offset + 1] & 0b00111111) < 0b00010000
                {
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
        }
        _ => {}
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
            str: String::from_utf8_lossy(&bytes[..validity.valid_upto]).to_string(),
            byte_len: validity.valid_upto,
        }
    } else {
        Utf8String {
            str: String::new(),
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
        valid_upto: bytes.len(),
    }
}

pub fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let first_byte = bytes[0];
    (first_byte & 0b10000000) == 0 || (first_byte & 0b11000000) == 0b11000000
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.index >= iter.str.len() {
        return Utf8Char {
            str: String::new(),
            byte_len: 0,
        };
    }

    let char_len = utf8_char_length(iter.str.as_bytes(), iter.index).unwrap_or(0) as usize;
    let next_index = iter.index + char_len;
    let result = Utf8Char {
        str: iter.str[iter.index..next_index].to_string(),
        byte_len: char_len as u8,
    };
    iter.index = next_index;
    result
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
            buffer.extend_from_slice(&[0xEF, 0xBF, 0xBD]); // U+FFFD
            offset += 1;
        }
    }

    OwnedUtf8String {
        str: String::from_utf8(buffer.clone()).unwrap_or_else(|_| String::new()),
        byte_len: buffer.len(),
    }
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    let mut ch = Utf8Char {
        str: String::new(),
        byte_len: 0,
    };
    for _ in 0..=char_index {
        ch = next_utf8_char(&mut iter);
        if ch.byte_len == 0 {
            break;
        }
    }
    ch
}
```

This should resolve the compilation errors you encountered. The key changes were:
- Fixing the argument passed to `String::from_utf8_lossy` by borrowing the slice.
- Cloning the `buffer` before passing it to `String::from_utf8` to avoid moving it twice.
- Initializing `ch` with a default value to handle the case where `char_index` might be out of bounds.