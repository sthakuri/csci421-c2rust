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
    fn as_c_ptr(&self) -> *const c_char {
        self.str.as_ptr()
    }
}

impl Utf8Char {
    fn as_c_ptr(&self) -> *const c_char {
        self.str.as_ptr()
    }
}

impl Utf8String {
    fn as_c_ptr(&self) -> *const c_char {
        self.str.as_ptr()
    }
}

fn validate_utf8_char_impl(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    let mut i = offset;
    while i < bytes.len() {
        if (bytes[i] & 0b10000000) == 0 {
            // Single-byte UTF-8 character
            return Utf8CharValidity {
                valid: true,
                next_offset: i + 1,
            };
        } else if (bytes[i] & 0b11100000) == 0b11000000 {
            // Two-byte UTF-8 character
            if i + 1 < bytes.len() && (bytes[i + 1] & 0b11000000) == 0b10000000 {
                // Check for overlong encoding
                if (bytes[i] & 0b00011111) < 0b00000010 {
                    return Utf8CharValidity {
                        valid: false,
                        next_offset: i,
                    };
                }
                return Utf8CharValidity {
                    valid: true,
                    next_offset: i + 2,
                };
            }
        } else if (bytes[i] & 0b11110000) == 0b11110000 {
            // Three-byte UTF-8 character
            if i + 2 < bytes.len()
                && (bytes[i + 1] & 0b11000000) == 0b10000000
                && (bytes[i + 2] & 0b11000000) == 0b10000000
            {
                // Check for overlong encoding and UTF-16 surrogates
                if (bytes[i + 0] & 0b00001111) == 0b00000000
                    && (bytes[i + 1] & 0b00111111) < 0b00100000
                    || (bytes[i + 0] == 0b11101101
                        && (bytes[i + 1] >= 0b10100000 && bytes[i + 1] <= 0b10111111))
                {
                    return Utf8CharValidity {
                        valid: false,
                        next_offset: i,
                    };
                }
                return Utf8CharValidity {
                    valid: true,
                    next_offset: i + 3,
                };
            }
        } else if (bytes[i] & 0b11111000) == 0b11111000 {
            // Four-byte UTF-8 character
            if i + 3 < bytes.len()
                && (bytes[i + 1] & 0b11000000) == 0b10000000
                && (bytes[i + 2] & 0b11000000) == 0b10000000
                && (bytes[i + 3] & 0b11000000) == 0b10000000
            {
                // Check for overlong encoding
                if (bytes[i + 0] & 0b00000111) == 0b00000000
                    && (bytes[i + 1] & 0b00111111) < 0b00010000
                {
                    return Utf8CharValidity {
                        valid: false,
                        next_offset: i,
                    };
                }
                return Utf8CharValidity {
                    valid: true,
                    next_offset: i + 4,
                };
            }
        }
        i += 1;
    }
    Utf8CharValidity {
        valid: false,
        next_offset: offset,
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String {
            str: self.str.clone(),
            byte_len: self.byte_len,
        }
    }
}

impl Utf8String {
    pub fn new(str: String) -> Self {
        let byte_len = str.len();
        Utf8String {
            str: CString::new(str).unwrap(),
            byte_len,
        }
    }

    pub fn slice(&self, byte_index: usize, byte_len: usize) -> Option<Utf8String> {
        let slice_bytes = self.str.as_bytes().get(byte_index..byte_index + byte_len)?;
        if is_utf8_char_boundary(slice_bytes) {
            Some(Utf8String {
                str: CString::new(&slice_bytes[..byte_len]).unwrap(),
                byte_len,
            })
        } else {
            None
        }
    }

    pub fn nth_char(&self, char_index: usize) -> Option<Utf8Char> {
        let mut offset = 0;
        let mut count = 0;
        let bytes = self.str.as_bytes();

        while count < char_index && offset < bytes.len() {
            let char_validity = validate_utf8_char_impl(bytes, offset);
            if char_validity.valid {
                offset = char_validity.next_offset;
                count += 1;
            } else {
                break;
            }
        }

        if count == char_index {
            let char_length = validate_utf8_char_impl(bytes, offset).next_offset - offset;
            Some(Utf8Char {
                str: CString::new(&bytes[offset..offset + char_length]).unwrap(),
                byte_len: char_length as u8,
            })
        } else {
            None
        }
    }

    pub fn char_count(&self) -> usize {
        let bytes = self.str.as_bytes();
        let mut count = 0;
        let mut offset = 0;

        while offset < bytes.len() {
            let char_validity = validate_utf8_char_impl(bytes, offset);
            if char_validity.valid {
                offset = char_validity.next_offset;
                count += 1;
            } else {
                break;
            }
        }

        count
    }
}

impl Utf8CharIter {
    pub fn new(ustr: Utf8String) -> Self {
        Utf8CharIter {
            str: ustr.str.clone(),
            offset: 0,
        }
    }

    pub fn next(&mut self) -> Option<Utf8Char> {
        if self.offset >= self.str.as_bytes().len() {
            return None;
        }

        let char_validity = validate_utf8_char_impl(self.str.as_bytes(), self.offset);
        if !char_validity.valid {
            return None;
        }

        let char_length = char_validity.next_offset - self.offset;
        self.offset = char_validity.next_offset;

        Some(Utf8Char {
            str: CString::new(&self.str.as_bytes()[self.offset - char_length..self.offset]).unwrap(),
            byte_len: char_length as u8,
        })
    }
}

pub fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    validate_utf8_char_impl(bytes, offset)
}

pub fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    let mut offset = 0;
    let mut valid_upto = 0;
    let mut result = true;

    while offset < bytes.len() {
        let char_validity = validate_utf8_char_impl(bytes, offset);
        if char_validity.valid {
            offset = char_validity.next_offset;
            valid_upto = offset;
        } else {
            result = false;
            break;
        }
    }

    Utf8Validity {
        valid: result,
        valid_upto,
    }
}

pub fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String::new(CString::new(String::from_utf8_lossy(bytes).into_owned()).unwrap())
    } else {
        Utf8String::new(CString::new("").unwrap())
    }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut buffer = Vec::with_capacity(bytes.len() * 3 + 1);
    let mut offset = 0;

    while offset < bytes.len() {
        let char_validity = validate_utf8_char_impl(bytes, offset);
        if char_validity.valid {
            buffer.extend_from_slice(&bytes[offset..char_validity.next_offset]);
            offset = char_validity.next_offset;
        } else {
            buffer.extend_from_slice(&[0xEF, 0xBF, 0xBD]); // �
            offset += 1;
        }
    }

    OwnedUtf8String {
        str: CString::new(buffer).unwrap(),
        byte_len: offset,
    }
}

pub fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.str = CString::new("").unwrap();
    owned_str.byte_len = 0;
}

pub fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    match bytes.first() {
        Some(&b) => b <= 0b01111111 || b >= 0b11000000,
        None => true,
    }
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    owned_str.as_utf8_string()
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Option<Utf8Char> {
    iter.next()
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    ustr.nth_char(char_index).unwrap_or_else(|| Utf8Char {
        str: CString::new("").unwrap(),
        byte_len: 0,
    })
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    let bytes = uchar.str.as_bytes();
    match bytes.len() {
        1 => (bytes[0] & 0b01111111) as u32,
        2 => ((bytes[0] & 0b00011111) as u32) << 6 | (bytes[1] & 0b00111111) as u32,
        3 => ((bytes[0] & 0b00001111) as u32) << 12
            | ((bytes[1] & 0b00111111) as u32) << 6
            | (bytes[2] & 0b00111111) as u32,
        4 => ((bytes[0] & 0b00000111) as u32) << 18
            | ((bytes[1] & 0b00111111) as u32) << 12
            | ((bytes[2] & 0b00111111) as u32) << 6
            | (bytes[3] & 0b00111111) as u32,
        _ => 0,
    }
}

pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    match ustr.slice(byte_index, byte_len) {
        Some(sliced_str) => sliced_str,
        None => Utf8String::new(CString::new("").unwrap()),
    }
}
```