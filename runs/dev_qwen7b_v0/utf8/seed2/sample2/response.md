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
        2 => ((u32::from(uchar.str[0]) & 0b00011111) << 6) | u32::from(uchar.str[1] & 0b00111111),
        3 => ((u32::from(uchar.str[0]) & 0b00001111) << 12)
            | ((u32::from(uchar.str[1]) & 0b00111111) << 6)
            | u32::from(uchar.str[2] & 0b00111111),
        4 => ((u32::from(uchar.str[0]) & 0b00000111) << 18)
            | ((u32::from(uchar.str[1]) & 0b00111111) << 12)
            | ((u32::from(uchar.str[2]) & 0b00111111) << 6)
            | u32::from(uchar.str[3] & 0b00111111),
        _ => 0, // unreachable
    }
}

fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.str.clear();
    owned_str.byte_len = 0;
}

fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut iter = Utf8CharIter {
        str: ustr.str.clone(),
        offset: 0,
    };

    while let Some(_) = next_utf8_char(&mut iter) {
        count += 1;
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
    if bytes.is_empty() || offset >= bytes.len() {
        return Utf8CharValidity::new(false, offset);
    }

    if (bytes[offset] & 0b10000000) == 0b00000000 {
        return Utf8CharValidity::new(true, offset + 1);
    }

    if (bytes[offset] & 0b11100000) == 0b11000000
        && (bytes.get(offset + 1).unwrap_or(&0) & 0b11000000) == 0b10000000
    {
        if (bytes[offset] & 0b00011111) < 0b00000010 {
            return Utf8CharValidity::new(false, offset);
        }
        return Utf8CharValidity::new(true, offset + 2);
    }

    if (bytes[offset] & 0b11110000) == 0b11110000
        && (bytes.get(offset + 1).unwrap_or(&0) & 0b11000000) == 0b10000000
        && (bytes.get(offset + 2).unwrap_or(&0) & 0b11000000) == 0b10000000
    {
        if ((bytes[offset] & 0b00001111) == 0b00000000
            && (bytes[offset + 1] & 0b00111111) < 0b00100000)
            || ((bytes[offset] & 0b00001111) == 0b00000000
                && (bytes[offset + 1] & 0b00111111) == 0b00100000
                && (bytes[offset + 2] & 0b11111100) == 0b11111100)
        {
            return Utf8CharValidity::new(false, offset);
        }
        return Utf8CharValidity::new(true, offset + 3);
    }

    if (bytes[offset] & 0b11111000) == 0b11111000
        && (bytes.get(offset + 1).unwrap_or(&0) & 0b11000000) == 0b10000000
        && (bytes.get(offset + 2).unwrap_or(&0) & 0b11000000) == 0b10000000
        && (bytes.get(offset + 3).unwrap_or(&0) & 0b11000000) == 0b10000000
    {
        if ((bytes[offset] & 0b00000111) == 0b00000000
            && (bytes[offset + 1] & 0b00111111) < 0b00010000)
            || ((bytes[offset] & 0b00000111) == 0b00000000
                && (bytes[offset + 1] & 0b00111111) == 0b00010000
                && (bytes[offset + 2] & 0b11111100) == 0b11111100)
        {
            return Utf8CharValidity::new(false, offset);
        }
        return Utf8CharValidity::new(true, offset + 4);
    }

    Utf8CharValidity::new(false, offset)
}

fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    if bytes.is_empty() {
        return Utf8Validity::new(false, 0);
    }

    let mut offset = 0;

    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            offset = char_validity.next_offset;
        } else {
            return Utf8Validity::new(false, offset);
        }
    }

    Utf8Validity::new(true, offset)
}

fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }

    (bytes[0] & 0b10000000) == 0b00000000 || (bytes[0] & 0b11100000) == 0b11000000
}

fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

fn next_utf8_char(iter: &mut Utf8CharIter) -> Option<Utf8Char> {
    if iter.offset >= iter.str.len() {
        return None;
    }

    let curr_boundary = &iter.str[iter.offset];

    let byte_len = if is_utf8_char_boundary(curr_boundary) {
        1
    } else {
        let mut len = 1;
        while !is_utf8_char_boundary(&iter.str[iter.offset + len]) {
            len += 1;
        }
        len
    };

    let ch = &iter.str[iter.offset..iter.offset + byte_len];
    iter.offset += byte_len;

    Some(Utf8Char::new_from_slice(ch))
}

fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String {
            str: bytes.to_vec(),
            byte_len: validity.valid_upto,
        }
    } else {
        Utf8String {
            str: Vec::new(),
            byte_len: 0,
        }
    }
}

fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut result = OwnedUtf8String::new_with_capacity(bytes.len() * 3 + 1);

    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);

        if char_validity.valid {
            result.push_slice(&bytes[offset..char_validity.next_offset]);
            offset = char_validity.next_offset;
        } else {
            result.push(0xEF);
            result.push(0xBF);
            result.push(0xBD);
            offset += 1;
        }
    }

    result.push(0);

    OwnedUtf8String {
        str: result.str,
        byte_len: result.byte_len - 1,
    }
}

fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    for _ in 0..char_index {
        if next_utf8_char(&mut iter).is_none() {
            return Utf8Char::new_from_slice(b"\0");
        }
    }
    next_utf8_char(&mut iter).unwrap_or_else(|| Utf8Char::new_from_slice(b"\0"))
}
```