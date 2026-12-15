### FILE: src/utf8.rs

```rust
// Import necessary modules
use std::convert::TryFrom;
use std::fmt;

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
struct Utf8CharValidity {
    valid: bool,
    next_offset: usize,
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

impl Utf8CharIter {
    fn new(ustr: Utf8String) -> Self {
        Utf8CharIter {
            str: ustr.str.clone(),
            pos: 0,
        }
    }
}

// Function Definitions
fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let start = byte_index.min(ustr.byte_len);
    let end = byte_index.checked_add(byte_len).unwrap_or(ustr.byte_len).min(ustr.byte_len);
    let sub_str = &ustr.str[start..end];
    let byte_len = sub_str.len();

    Utf8String {
        str: sub_str.to_string(),
        byte_len,
    }
}

fn unicode_code_point(uchar: Utf8Char) -> u32 {
    match uchar.byte_len {
        1 => u32::from(uchar.str.as_bytes()[0]),
        2 => {
            let b1 = uchar.str.as_bytes()[0];
            let b2 = uchar.str.as_bytes()[1];
            ((u32::from(b1) & 0b0001_1111) << 6) | (u32::from(b2) & 0b0011_1111)
        },
        3 => {
            let b1 = uchar.str.as_bytes()[0];
            let b2 = uchar.str.as_bytes()[1];
            let b3 = uchar.str.as_bytes()[2];
            ((u32::from(b1) & 0b0000_1111) << 12) | ((u32::from(b2) & 0b0011_1111) << 6) | (u32::from(b3) & 0b0011_1111)
        },
        4 => {
            let b1 = uchar.str.as_bytes()[0];
            let b2 = uchar.str.as_bytes()[1];
            let b3 = uchar.str.as_bytes()[2];
            let b4 = uchar.str.as_bytes()[3];
            ((u32::from(b1) & 0b0000_0111) << 18) | ((u32::from(b2) & 0b0011_1111) << 12) | ((u32::from(b3) & 0b0011_1111) << 6) | (u32::from(b4) & 0b0011_1111)
        },
        _ => 0, // unreachable
    }
}

fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.str.clear();
    owned_str.byte_len = 0;
}

fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut pos = 0;
    while pos < ustr.byte_len {
        let char_validity = validate_utf8_char(ustr.str.as_bytes(), pos);
        if char_validity.valid {
            pos = char_validity.next_offset;
            count += 1;
        } else {
            pos = char_validity.next_offset;
        }
    }
    count
}

fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter::new(ustr)
}

fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    if offset >= bytes.len() {
        return Utf8CharValidity { valid: false, next_offset: offset };
    }

    let first_byte = bytes[offset];

    if (first_byte & 0b1000_0000) == 0b0000_0000 {
        return Utf8CharValidity { valid: true, next_offset: offset + 1 };
    }

    let num_leading_ones = first_byte.leading_ones() as usize;

    if num_leading_ones == 1 || num_leading_ones > 4 || offset + num_leading_ones > bytes.len() {
        return Utf8CharValidity { valid: false, next_offset: offset };
    }

    let expected_following_bytes = num_leading_ones - 1;
    let following_bytes = &bytes[offset + 1..offset + 1 + expected_following_bytes];

    for b in following_bytes {
        if (*b & 0b1100_0000) != 0b1000_0000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
    }

    let next_offset = offset + 1 + expected_following_bytes;

    Utf8CharValidity { valid: true, next_offset }
}

fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let utf8_validity = validate_utf8(bytes);

    if !utf8_validity.valid {
        return Utf8String { str: String::new(), byte_len: 0 };
    }

    Utf8String {
        str: String::from_utf8(bytes[..utf8_validity.valid_upto].to_vec()).unwrap(),
        byte_len: utf8_validity.valid_upto,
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
    bytes.is_empty() || (bytes.first().map(|&b| (b & 0b1100_0000) != 0b1000_0000).unwrap_or(false))
}

fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.pos >= iter.str.len() {
        return Utf8Char {
            str: String::new(),
            byte_len: 0,
        };
    }

    let start = iter.pos;
    let char_validity = validate_utf8_char(iter.str.as_bytes(), iter.pos);

    if !char_validity.valid {
        iter.pos = iter.str.len();
        return Utf8Char {
            str: String::from_utf8(vec![0xFF, 0xFD]).unwrap(),
            byte_len: 3,
        };
    }

    iter.pos = char_validity.next_offset;

    let byte_len = char_validity.next_offset - start;
    let utf8_char = &iter.str[start..start + byte_len];

    Utf8Char {
        str: utf8_char.to_string(),
        byte_len: byte_len as u8,
    }
}

fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut result = String::with_capacity(bytes.len());
    let mut pos = 0;

    while pos < bytes.len() {
        let char_validity = validate_utf8_char(bytes, pos);

        if char_validity.valid {
            result.push_str(&std::str::from_utf8(&bytes[pos..char_validity.next_offset]).unwrap());
            pos = char_validity.next_offset;
        } else {
            result.push('\u{FFFD}');
            pos = char_validity.next_offset;
        }
    }

    OwnedUtf8String {
        str: result,
        byte_len: result.len(),
    }
}

fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut pos = 0;
    let mut count = 0;

    while pos < ustr.byte_len {
        let char_validity = validate_utf8_char(ustr.str.as_bytes(), pos);

        if char_validity.valid {
            if count == char_index {
                return next_utf8_char(&mut Utf8CharIter::new(Utf8String {
                    str: ustr.str.clone(),
                    byte_len: ustr.byte_len,
                }));
            }

            pos = char_validity.next_offset;
            count += 1;
        } else {
            pos = char_validity.next_offset;
        }
    }

    Utf8Char {
        str: String::new(),
        byte_len: 0,
    }
}
```