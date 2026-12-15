### FILE: src/utf8.rs
```rust
// Import necessary modules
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
    pub str: CString,
    pub byte_len: usize,
}
#[derive(Debug, Clone)]
pub struct Utf8Char {
    pub str: CString,
    pub byte_len: u8,
}
#[derive(Debug, Clone)]
pub struct Utf8CharValidity {
    pub valid: bool,
    pub next_offset: usize,
}
#[derive(Debug, Clone)]
pub struct Utf8String {
    pub str: CString,
    pub byte_len: usize,
}
#[derive(Debug, Clone)]
pub struct Utf8CharIter {
    pub str: CString,
    pub offset: usize,
}

// Function Definitions
impl OwnedUtf8String {
    fn free(&mut self) {
        unsafe {
            libc::free(self.str.as_ptr() as *mut c_char);
        }
        self.str = CString::new("").unwrap();
        self.byte_len = 0;
    }
}

fn utf8_char_from_cstr(cstr: &CString) -> Utf8Char {
    let bytes = cstr.as_bytes_with_nul();
    let byte_len = bytes.len() as u8;
    Utf8Char {
        str: cstr.clone(),
        byte_len,
    }
}

fn utf8_char_to_cstr(uchar: &Utf8Char) -> CString {
    uchar.str.clone()
}

impl Utf8CharIter {
    pub fn new(ustr: &Utf8String) -> Self {
        Utf8CharIter {
            str: ustr.str.clone(),
            offset: 0,
        }
    }
}

pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    if byte_index > ustr.byte_len {
        return Utf8String {
            str: CString::new("").unwrap(),
            byte_len: 0,
        };
    }

    let end_index = byte_index.saturating_add(byte_len);
    if end_index > ustr.byte_len {
        return Utf8String {
            str: CString::new("").unwrap(),
            byte_len: 0,
        };
    }

    let slice = CString::from_vec_unchecked(ustr.str.as_bytes()[byte_index..end_index].to_vec());
    Utf8String {
        str: slice,
        byte_len: byte_len,
    }
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    let bytes = utf8_char_to_cstr(&uchar).as_bytes();
    match bytes.len() {
        1 => bytes[0] as u32 & 0b01111111,
        2 => ((bytes[0] & 0b00011111) as u32) << 6 | (bytes[1] & 0b00111111) as u32,
        3 => ((bytes[0] & 0b00001111) as u32) << 12 | ((bytes[1] & 0b00111111) as u32) << 6 | (bytes[2] & 0b00111111) as u32,
        4 => ((bytes[0] & 0b00000111) as u32) << 18 | ((bytes[1] & 0b00111111) as u32) << 12 | ((bytes[2] & 0b00111111) as u32) << 6 | (bytes[3] & 0b00111111) as u32,
        _ => 0,
    }
}

pub fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.free();
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut iter = Utf8CharIter::new(&ustr);
    while next_utf8_char(&mut iter).byte_len > 0 {
        count += 1;
    }
    count
}

pub fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter::new(&ustr)
}

pub fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    if offset >= bytes.len() {
        return Utf8CharValidity {
            valid: false,
            next_offset: offset,
        };
    }

    let first_byte = bytes[offset];
    if (first_byte & 0b10000000) == 0 {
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
        if (bytes[offset + 1] & 0b11000000) == 0b10000000 {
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
    } else if (first_byte & 0b11110000) == 0b11100000 {
        if offset + 2 >= bytes.len() {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }
        if (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 {
            if (first_byte & 0b00001111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00100000 {
                return Utf8CharValidity {
                    valid: false,
                    next_offset: offset,
                };
            }
            if (first_byte == 0b11101101) && (bytes[offset + 1] >= 0b10100000 && bytes[offset + 1] <= 0b10111111) {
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
    } else if (first_byte & 0b11111000) == 0b11110000 {
        if offset + 3 >= bytes.len() {
            return Utf8CharValidity {
                valid: false,
                next_offset: offset,
            };
        }
        if (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 && (bytes[offset + 3] & 0b11000000) == 0b10000000 {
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
    }

    Utf8CharValidity {
        valid: false,
        next_offset: offset,
    }
}

pub fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if !char_validity.valid {
            break;
        }
        offset = char_validity.next_offset;
    }
    Utf8String {
        str: CString::from_vec_unchecked(bytes[..offset].to_vec()),
        byte_len: offset,
    }
}

pub fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if !char_validity.valid {
            return Utf8Validity {
                valid: false,
                valid_upto: offset,
            };
        }
        offset = char_validity.next_offset;
    }
    Utf8Validity {
        valid: true,
        valid_upto: offset,
    }
}

pub fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    bytes.is_empty() || (bytes[0] & 0b10000000) == 0 || (bytes[0] & 0b11100000) == 0b11000000
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.offset >= iter.str.as_bytes().len() {
        return Utf8Char {
            str: CString::new("").unwrap(),
            byte_len: 0,
        };
    }

    let curr_boundary = iter.str.as_bytes()[iter.offset];
    iter.offset += 1;
    let mut byte_len = 1;

    while iter.offset < iter.str.as_bytes().len() && !is_utf8_char_boundary(&iter.str.as_bytes()[iter.offset..=iter.offset]) {
        iter.offset += 1;
        byte_len += 1;
    }

    let slice = iter.str.slice(iter.offset - byte_len..iter.offset);
    Utf8Char {
        str: CString::new(slice).unwrap(),
        byte_len,
    }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut buffer = Vec::with_capacity(bytes.len() * 3 + 1);

    for &byte in bytes.iter() {
        if is_utf8_char_boundary(&[byte]) {
            buffer.push(byte);
        } else {
            buffer.extend([0xEF, 0xBF, 0xBD]);
        }
    }

    buffer.push(b'\0');

    OwnedUtf8String {
        str: CString::from_vec_unchecked(buffer),
        byte_len: buffer.len() - 1,
    }
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    for _ in 0..char_index {
        if next_utf8_char(&mut iter).byte_len == 0 {
            return Utf8Char {
                str: CString::new("").unwrap(),
                byte_len: 0,
            };
        }
    }
    next_utf8_char(&mut iter)
}
```