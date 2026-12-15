The errors indicate that all the functions you're trying to use in your tests are private. To fix this, you need to declare these functions as `pub` so they can be accessed outside the module where they are defined.

Here is the corrected version of `src/utf8.rs`:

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
    pub pos: usize,
}

// Function Definitions
impl OwnedUtf8String {
    pub fn new(s: String) -> Self {
        let byte_len = s.len();
        OwnedUtf8String { str: s, byte_len }
    }
}

impl Utf8Char {
    pub fn new(s: String) -> Self {
        let byte_len = s.len() as u8;
        Utf8Char { str: s, byte_len }
    }
}

impl Utf8String {
    pub fn new(s: String) -> Self {
        let byte_len = s.len();
        Utf8String { str: s, byte_len }
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.str.as_bytes()
    }
}

impl Utf8CharIter {
    pub fn new(ustr: Utf8String) -> Self {
        Utf8CharIter {
            str: ustr.str.clone(),
            pos: 0,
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
        if offset + 1 >= bytes.len() {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }
        let second_byte = bytes[offset + 1];
        if (second_byte & 0b11000000) == 0b10000000 {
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
    } else if (first_byte & 0b11110000) == 0b11110000 {
        if offset + 2 >= bytes.len() {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }
        let second_byte = bytes[offset + 1];
        let third_byte = bytes[offset + 2];
        if (second_byte & 0b11000000) == 0b10000000
            && (third_byte & 0b11000000) == 0b10000000
        {
            if ((first_byte & 0b00001111) == 0b00000000 && (second_byte & 0b00111111) < 0b00100000)
                || (first_byte == 0b11101101 && second_byte >= 0b10100000 && second_byte <= 0b10111111)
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
    } else if (first_byte & 0b11111000) == 0b11111000 {
        if offset + 3 >= bytes.len() {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }
        let second_byte = bytes[offset + 1];
        let third_byte = bytes[offset + 2];
        let fourth_byte = bytes[offset + 3];
        if (second_byte & 0b11000000) == 0b10000000
            && (third_byte & 0b11000000) == 0b10000000
            && (fourth_byte & 0b11000000) == 0b10000000
        {
            if ((first_byte & 0b00000111) == 0b00000000 && (second_byte & 0b00111111) < 0b00010000) {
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
    let mut char_validity = validate_utf8_char(bytes, offset);

    while char_validity.valid {
        offset = char_validity.next_offset;
        char_validity = validate_utf8_char(bytes, offset);
    }

    Utf8Validity {
        valid: char_validity.valid,
        valid_upto: offset,
    }
}

pub fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String::new(String::from_utf8_lossy(bytes).into())
    } else {
        Utf8String::new(String::new())
    }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let len = bytes.len();
    let worst_case_size = len * 3 + 1;
    let mut buffer = vec![0u8; worst_case_size];

    let mut buffer_offset = 0;
    let mut offset = 0;

    while offset < len {
        let char_validity = validate_utf8_char(bytes, offset);

        if char_validity.valid {
            let char_len = char_validity.next_offset - offset;
            buffer.splice(buffer_offset..buffer_offset, bytes[offset..offset + char_len].to_vec());
            buffer_offset += char_len;
            offset = char_validity.next_offset;
        } else {
            buffer.splice(buffer_offset..buffer_offset + 3, vec![0xEF, 0xBF, 0xBD]);
            buffer_offset += 3;
            offset += 1;
        }
    }

    buffer.push(0); // Null terminator

    OwnedUtf8String::new(String::from_utf8_lossy(&buffer).into())
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String::new(owned_str.str.clone())
}

pub fn free_owned_utf8_string(_owned_str: &mut OwnedUtf8String) {
    // In Rust, memory management is handled automatically, so there's nothing to do here.
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut iter = make_utf8_char_iter(ustr);
    while next_utf8_char(&mut iter).byte_len > 0 {
        count += 1;
    }
    count
}

pub fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter::new(ustr)
}

pub fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }
    let byte = bytes[0];
    (byte & 0b10000000) == 0b00000000 || (byte & 0b11000000) == 0b11000000
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.pos >= iter.str.len() {
        return Utf8Char::new(String::new());
    }

    let curr_boundary = &iter.str[iter.pos..];
    let byte_len = if is_utf8_char_boundary(curr_boundary.as_bytes()) {
        1
    } else {
        let mut i = 1;
        while !is_utf8_char_boundary(&curr_boundary[i..].as_bytes()) {
            i += 1;
        }
        i
    };

    iter.pos += byte_len;
    Utf8Char::new(curr_boundary[..byte_len].to_string())
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    for _ in 0..char_index {
        if next_utf8_char(&mut iter).byte_len == 0 {
            break;
        }
    }
    next_utf8_char(&mut iter)
}

pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    if byte_index > ustr.byte_len {
        return Utf8String::new(String::new());
    }

    let mut offset = byte_index;
    while offset < ustr.byte_len && !is_utf8_char_boundary(ustr.as_bytes()[offset..=offset].as_ref()) {
        offset += 1;
    }

    let mut excl_end_byte_index = offset + byte_len;
    if excl_end_byte_index > ustr.byte_len {
        excl_end_byte_index = ustr.byte_len;
    }

    while excl_end_byte_index < ustr.byte_len && !is_utf8_char_boundary(ustr.as_bytes()[excl_end_byte_index..=excl_end_byte_index].as_ref()) {
        excl_end_byte_index -= 1;
    }

    Utf8String::new(ustr.str[offset..excl_end_byte_index].to_string())
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    match uchar.byte_len {
        1 => u32::from(uchar.str.as_bytes()[0]),
        2 => (u32::from(uchar.str.as_bytes()[0] & 0b00011111) << 6)
            | u32::from(uchar.str.as_bytes()[1] & 0b00111111),
        3 => (u32::from(uchar.str.as_bytes()[0] & 0b00001111) << 12)
            | (u32::from(uchar.str.as_bytes()[1] & 0b00111111) << 6)
            | u32::from(uchar.str.as_bytes()[2] & 0b00111111),
        4 => (u32::from(uchar.str.as_bytes()[0] & 0b00000111) << 18)
            | (u32::from(uchar.str.as_bytes()[1] & 0b00111111) << 12)
            | (u32::from(uchar.str.as_bytes()[2] & 0b00111111) << 6)
            | u32::from(uchar.str.as_bytes()[3] & 0b00111111),
        _ => 0,
    }
}
```

This should resolve the errors related to private functions being inaccessible. Now, these functions can be used in your tests without any issues.