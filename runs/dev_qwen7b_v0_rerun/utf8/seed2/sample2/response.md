```rust
// Import necessary modules
use std::ffi::CStr;
use std::os::raw::c_char;

// Struct Definitions
#[derive(Debug, Clone)]
pub struct Utf8Validity {
    pub valid: bool,
    pub valid_upto: usize,
}

#[derive(Debug, Clone)]
pub struct OwnedUtf8String {
    pub str: Vec<u8>,
    pub byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8Char {
    pub str: Vec<u8>,
    pub byte_len: u8,
}

#[derive(Debug, Clone)]
pub struct Utf8CharValidity {
    pub valid: bool,
    pub next_offset: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8String {
    pub str: Vec<u8>,
    pub byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8CharIter {
    pub str: Vec<u8>,
    pub offset: usize,
}

// Function Definitions
impl Utf8String {
    fn new_from_cstr(cstr: &CStr) -> Self {
        let bytes = cstr.to_bytes();
        let byte_len = bytes.len();
        Self {
            str: bytes.to_vec(),
            byte_len,
        }
    }
}

impl OwnedUtf8String {
    fn new_with_capacity(capacity: usize) -> Self {
        Self {
            str: Vec::with_capacity(capacity),
            byte_len: 0,
        }
    }

    fn push(&mut self, byte: u8) {
        self.str.push(byte);
        self.byte_len += 1;
    }
}

impl Utf8Char {
    fn new_from_slice(slice: &[u8]) -> Self {
        let byte_len = slice.len();
        Self {
            str: slice.to_vec(),
            byte_len: byte_len as u8,
        }
    }
}

impl Utf8CharValidity {
    fn new(valid: bool, next_offset: usize) -> Self {
        Self { valid, next_offset }
    }
}

fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    if byte_index > ustr.byte_len {
        return Utf8String {
            str: vec![],
            byte_len: 0,
        };
    }

    let excl_end_byte_index = byte_index + byte_len;
    if excl_end_byte_index > ustr.byte_len {
        return Utf8String {
            str: ustr.str.clone(),
            byte_len: ustr.byte_len,
        };
    }

    let mut result = Vec::new();
    result.extend_from_slice(&ustr.str[byte_index..excl_end_byte_index]);

    Utf8String {
        str: result,
        byte_len: excl_end_byte_index - byte_index,
    }
}

fn unicode_code_point(uchar: Utf8Char) -> u32 {
    match uchar.byte_len {
        1 => u32::from(uchar.str[0]),
        2 => (u32::from(uchar.str[0]) & 0b00011111) << 6 | u32::from(uchar.str[1]) & 0b00111111,
        3 => (u32::from(uchar.str[0]) & 0b00001111) << 12
            | (u32::from(uchar.str[1]) & 0b00111111) << 6
            | u32::from(uchar.str[2]) & 0b00111111,
        4 => (u32::from(uchar.str[0]) & 0b00000111) << 18
            | (u32::from(uchar.str[1]) & 0b00111111) << 12
            | (u32::from(uchar.str[2]) & 0b00111111) << 6
            | u32::from(uchar.str[3]) & 0b00111111,
        _ => 0, // unreachable
    }
}

fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.str.clear();
    owned_str.byte_len = 0;
}

fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut offset = 0;

    while offset < ustr.byte_len {
        let char_validity = validate_utf8_char(&ustr.str, offset);
        if char_validity.valid {
            offset = char_validity.next_offset;
            count += 1;
        } else {
            break;
        }
    }

    count
}

fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter {
        str: ustr.str.clone(),
        offset: 0,
    }
}

fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    let byte = bytes[offset];

    // Single-byte UTF-8 characters have the form 0xxxxxxx
    if (byte & 0b10000000) == 0b00000000 {
        return Utf8CharValidity::new(true, offset + 1);
    }

    // Two-byte UTF-8 characters have the form 110xxxxx 10xxxxxx
    if (byte & 0b11100000) == 0b11000000 {
        if offset + 1 >= bytes.len() {
            return Utf8CharValidity::new(false, offset);
        }

        let second_byte = bytes[offset + 1];
        if (second_byte & 0b11000000) == 0b10000000 {
            // Check for overlong encoding
            if (byte & 0b00011111) < 0b00000010 {
                return Utf8CharValidity::new(false, offset);
            }

            return Utf8CharValidity::new(true, offset + 2);
        }
    }

    // Three-byte UTF-8 characters have the form 1110xxxx 10xxxxxx 10xxxxxx
    if (byte & 0b11110000) == 0b11110000 {
        if offset + 2 >= bytes.len() {
            return Utf8CharValidity::new(false, offset);
        }

        let second_byte = bytes[offset + 1];
        let third_byte = bytes[offset + 2];
        if (second_byte & 0b11000000) == 0b10000000 && (third_byte & 0b11000000) == 0b10000000 {
            // Check for overlong encoding
            if (byte & 0b00001111) == 0b00000000 && (second_byte & 0b00111111) < 0b00100000 {
                return Utf8CharValidity::new(false, offset);
            }

            // Reject UTF-16 surrogates
            if byte == 0b11101101 && second_byte >= 0b10100000 && second_byte <= 0b10111111 {
                return Utf8CharValidity::new(false, offset);
            }

            return Utf8CharValidity::new(true, offset + 3);
        }
    }

    // Four-byte UTF-8 characters have the form 11110xxx 10xxxxxx 10xxxxxx 10xxxxxx
    if (byte & 0b11111000) == 0b11110000 {
        if offset + 3 >= bytes.len() {
            return Utf8CharValidity::new(false, offset);
        }

        let second_byte = bytes[offset + 1];
        let third_byte = bytes[offset + 2];
        let fourth_byte = bytes[offset + 3];
        if (second_byte & 0b11000000) == 0b10000000
            && (third_byte & 0b11000000) == 0b10000000
            && (fourth_byte & 0b11000000) == 0b10000000
        {
            // Check for overlong encoding
            if (byte & 0b00000111) == 0b00000000 && (second_byte & 0b00111111) < 0b00010000 {
                return Utf8CharValidity::new(false, offset);
            }

            return Utf8CharValidity::new(true, offset + 4);
        }
    }

    Utf8CharValidity::new(false, offset)
}

fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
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

fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }

    let byte = bytes.first().unwrap();
    (byte & 0b10000000) == 0b00000000 || (byte & 0b11000000) == 0b11000000
}

fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.offset >= iter.str.len() {
        return Utf8Char {
            str: vec![],
            byte_len: 0,
        };
    }

    let start_offset = iter.offset;

    let byte = iter.str[start_offset];
    if (byte & 0b10000000) == 0b00000000 {
        iter.offset += 1;
        return Utf8Char {
            str: vec![byte],
            byte_len: 1,
        };
    }

    if (byte & 0b11100000) == 0b11000000 {
        if iter.offset + 1 >= iter.str.len() {
            return Utf8Char {
                str: vec![],
                byte_len: 0,
            };
        }

        let second_byte = iter.str[iter.offset + 1];
        if (second_byte & 0b11000000) == 0b10000000 {
            iter.offset += 2;
            return Utf8Char {
                str: iter.str[start_offset..iter.offset].to_vec(),
                byte_len: 2,
            };
        }
    }

    if (byte & 0b11110000) == 0b11110000 {
        if iter.offset + 2 >= iter.str.len() {
            return Utf8Char {
                str: vec![],
                byte_len: 0,
            };
        }

        let second_byte = iter.str[iter.offset + 1];
        let third_byte = iter.str[iter.offset + 2];
        if (second_byte & 0b11000000) == 0b10000000 && (third_byte & 0b11000000) == 0b10000000 {
            iter.offset += 3;
            return Utf8Char {
                str: iter.str[start_offset..iter.offset].to_vec(),
                byte_len: 3,
            };
        }
    }

    if (byte & 0b11111000) == 0b11111000 {
        if iter.offset + 3 >= iter.str.len() {
            return Utf8Char {
                str: vec![],
                byte_len: 0,
            };
        }

        let second_byte = iter.str[iter.offset + 1];
        let third_byte = iter.str[iter.offset + 2];
        let fourth_byte = iter.str[iter.offset + 3];
        if (second_byte & 0b11000000) == 0b10000000
            && (third_byte & 0b11000000) == 0b10000000
            && (fourth_byte & 0b11000000) == 0b10000000
        {
            iter.offset += 4;
            return Utf8Char {
                str: iter.str[start_offset..iter.offset].to_vec(),
                byte_len: 4,
            };
        }
    }

    Utf8Char {
        str: vec![],
        byte_len: 0,
    }
}

fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let mut result = Vec::new();

    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            result.extend_from_slice(&bytes[offset..char_validity.next_offset]);
            offset = char_validity.next_offset;
        } else {
            break;
        }
    }

    Utf8String {
        str: result,
        byte_len: offset,
    }
}

fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut result = OwnedUtf8String::new_with_capacity(bytes.len());

    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            result.extend_from_slice(&bytes[offset..char_validity.next_offset]);
            offset = char_validity.next_offset;
        } else {
            // Insert the UTF-8 bytes for U+FFFD (�)
            result.push(0xEF);
            result.push(0xBF);
            result.push(0xBD);
            offset += 1;
        }
    }

    Utf8String {
        str: result.str.clone(),
        byte_len: result.byte_len,
    }
}

fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);

    let mut count = 0;
    while count < char_index {
        let ch = next_utf8_char(&mut iter);
        if ch.byte_len == 0 {
            return Utf8Char {
                str: vec![],
                byte_len: 0,
            };
        }
        count += 1;
    }

    next_utf8_char(&mut iter)
}
```