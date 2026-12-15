### FILE: src/utf8.rs
```rust
use std::ffi::CString;
use std::os::raw::c_char;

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

// Function Definitions
pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let s = CString::new(ustr.str.clone()).unwrap();
    let slice = s.as_bytes_with_nul()[byte_index..byte_index + byte_len].to_vec();
    let slice_str = String::from_utf8(slice).unwrap_or_else(|_| "".to_string());
    Utf8String {
        str: slice_str,
        byte_len: byte_len,
    }
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    match uchar.byte_len {
        1 => uchar.str.chars().next().unwrap() as u32,
        2 => {
            let b1 = uchar.str.as_bytes()[0];
            let b2 = uchar.str.as_bytes()[1];
            ((b1 & 0b00011111) as u32) << 6 | (b2 & 0b00111111) as u32
        },
        3 => {
            let b1 = uchar.str.as_bytes()[0];
            let b2 = uchar.str.as_bytes()[1];
            let b3 = uchar.str.as_bytes()[2];
            ((b1 & 0b00001111) as u32) << 12 | ((b2 & 0b00111111) as u32) << 6 | (b3 & 0b00111111) as u32
        },
        4 => {
            let b1 = uchar.str.as_bytes()[0];
            let b2 = uchar.str.as_bytes()[1];
            let b3 = uchar.str.as_bytes()[2];
            let b4 = uchar.str.as_bytes()[3];
            ((b1 & 0b00000111) as u32) << 18 | ((b2 & 0b00111111) as u32) << 12 | ((b3 & 0b00111111) as u32) << 6 | (b4 & 0b00111111) as u32
        },
        _ => 0,
    }
}

pub fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.str.clear();
    owned_str.byte_len = 0;
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut bytes = ustr.str.as_bytes();
    while !bytes.is_empty() {
        let mut offset = 1;
        match bytes[0] & 0b11111000 {
            0b11110000 => offset = 4,
            0b11100000 => offset = 3,
            0b11000000 => offset = 2,
            _ => {}
        }
        count += 1;
        bytes = &bytes[offset..];
    }
    count
}

pub fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter {
        str: ustr.str.clone(),
        index: 0,
    }
}

pub fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    if let Some(byte) = bytes.get(offset) {
        if byte & 0b10000000 == 0b00000000 {
            return Utf8CharValidity {
                valid: true,
                next_offset: offset + 1,
            };
        } else if byte & 0b11100000 == 0b11000000 {
            if let Some(&b1) = bytes.get(offset + 1) {
                if b1 & 0b11000000 == 0b10000000 {
                    let first_byte = bytes[offset];
                    if (first_byte & 0b00011111) >= 0b00000010 {
                        return Utf8CharValidity {
                            valid: true,
                            next_offset: offset + 2,
                        };
                    }
                }
            }
        } else if byte & 0b11110000 == 0b11100000 {
            if let Some(&b1) = bytes.get(offset + 1) {
                if b1 & 0b11000000 == 0b10000000 {
                    if let Some(&b2) = bytes.get(offset + 2) {
                        if b2 & 0b11000000 == 0b10000000 {
                            let first_byte = bytes[offset];
                            if (first_byte & 0b00001111) == 0b00000000 && (b1 & 0b00111111) >= 0b00100000 {
                                return Utf8CharValidity {
                                    valid: true,
                                    next_offset: offset + 3,
                                };
                            }
                        }
                    }
                }
            }
        } else if byte & 0b11111000 == 0b11110000 {
            if let Some(&b1) = bytes.get(offset + 1) {
                if b1 & 0b11000000 == 0b10000000 {
                    if let Some(&b2) = bytes.get(offset + 2) {
                        if b2 & 0b11000000 == 0b10000000 {
                            if let Some(&b3) = bytes.get(offset + 3) {
                                if b3 & 0b11000000 == 0b10000000 {
                                    let first_byte = bytes[offset];
                                    if (first_byte & 0b00000111) == 0b00000000 && (b1 & 0b00111111) >= 0b00010000 {
                                        return Utf8CharValidity {
                                            valid: true,
                                            next_offset: offset + 4,
                                        };
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Utf8CharValidity {
        valid: false,
        next_offset: offset,
    }
}

pub fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let c_str = CString::new(bytes).unwrap();
    let str = c_str.to_str().unwrap().to_string();
    let byte_len = str.len();
    Utf8String { str, byte_len }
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
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            offset = char_validity.next_offset;
        } else {
            break;
        }
    }

    Utf8Validity {
        valid: offset == bytes.len(),
        valid_upto: offset,
    }
}

pub fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }

    let first_byte = bytes[0];
    if (first_byte & 0b11111000) == 0b11110000 {
        first_byte & 0b00000111 == 0b00000000
    } else if (first_byte & 0b11100000) == 0b11100000 {
        first_byte & 0b00001111 >= 0b00000010
    } else if (first_byte & 0b11000000) == 0b11000000 {
        true
    } else {
        false
    }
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
            str: "".to_string(),
            byte_len: 0,
        };
    }

    let start_index = iter.index;
    let mut offset = 1;
    match iter.str[start_index] & 0b11111000 {
        0b11110000 => offset = 4,
        0b11100000 => offset = 3,
        0b11000000 => offset = 2,
        _ => {}
    }

    let end_index = start_index + offset;
    let byte_len = end_index - start_index;
    let str = iter.str[start_index..end_index].to_string();
    iter.index = end_index;

    Utf8Char { str, byte_len: byte_len as u8 }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    if bytes.is_empty() {
        return OwnedUtf8String {
            str: "".to_string(),
            byte_len: 0,
        };
    }

    let len = bytes.len();
    let worst_case_size = len * 3 + 1;

    let mut buffer = String::with_capacity(worst_case_size);
    let mut offset = 0;

    while offset < len {
        let char_validity = validate_utf8_char(bytes, offset);

        if char_validity.valid {
            let char_len = char_validity.next_offset - offset;
            buffer.push_str(&iter.str[offset..offset + char_len]);
            offset = char_validity.next_offset;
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
    let mut bytes = ustr.str.as_bytes();
    let mut count = 0;
    let mut start_index = 0;

    while count < char_index {
        let mut offset = 1;
        match bytes[0] & 0b11111000 {
            0b11110000 => offset = 4,
            0b11100000 => offset = 3,
            0b11000000 => offset = 2,
            _ => {}
        }
        count += 1;
        start_index = offset;
        bytes = &bytes[offset..];
    }

    let end_index = start_index + 1;
    let byte_len = end_index - start_index;
    let str = ustr.str[start_index..end_index].to_string();

    Utf8Char { str, byte_len: byte_len as u8 }
}
```