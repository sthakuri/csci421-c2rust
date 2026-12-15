```rust
// Import necessary modules
use std::ffi::CString;
use std::mem;
use std::ptr;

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
    pub str: *const c_char,
    pub remaining: usize,
}

// Function Definitions
impl OwnedUtf8String {
    pub fn into_inner(self) -> (CString, usize) {
        let mut buf = self.str.clone();
        mem::forget(self);
        (buf, self.byte_len)
    }
}

impl Drop for OwnedUtf8String {
    fn drop(&mut self) {
        unsafe {
            libc::free(self.str.as_ptr() as *mut libc::c_void);
        }
    }
}

fn utf8_char_to_cstr(uchar: &Utf8Char) -> CString {
    let s = &uchar.str[0..uchar.byte_len as usize];
    CString::new(s).unwrap_or_else(|_| CString::new("\u{FFFD}").unwrap())
}

pub fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    if byte_index > ustr.byte_len {
        return Utf8String {
            str: CString::new("").unwrap(),
            byte_len: 0,
        };
    }

    let excl_end_byte_index = byte_index.saturating_add(byte_len);
    if excl_end_byte_index > ustr.byte_len {
        excl_end_byte_index = ustr.byte_len;
    }

    let mut buf = CString::new("").unwrap();
    let mut offset = 0;
    let mut result_len = 0;

    while offset < excl_end_byte_index {
        let char_validity = validate_utf8_char(ustr.str.as_bytes(), offset);

        if char_validity.valid {
            let char_len = char_validity.next_offset - offset;
            buf.push_str(std::str::from_utf8(&ustr.str.as_bytes()[offset..offset + char_len]).unwrap());
            result_len += char_len;
            offset = char_validity.next_offset;
        } else {
            buf.push('\u{FFFD}');
            result_len += 3;
            offset += 1;
        }
    }

    Utf8String {
        str: buf,
        byte_len: result_len,
    }
}

pub fn unicode_code_point(uchar: Utf8Char) -> u32 {
    match uchar.byte_len {
        1 => uchar.str.as_bytes()[0] as u32 & 0b01111111,
        2 => ((uchar.str.as_bytes()[0] as u32 & 0b00011111) << 6)
            | (uchar.str.as_bytes()[1] as u32 & 0b00111111),
        3 => ((uchar.str.as_bytes()[0] as u32 & 0b00001111) << 12)
            | ((uchar.str.as_bytes()[1] as u32 & 0b00111111) << 6)
            | (uchar.str.as_bytes()[2] as u32 & 0b00111111),
        4 => ((uchar.str.as_bytes()[0] as u32 & 0b00000111) << 18)
            | ((uchar.str.as_bytes()[1] as u32 & 0b00111111) << 12)
            | ((uchar.str.as_bytes()[2] as u32 & 0b00111111) << 6)
            | (uchar.str.as_bytes()[3] as u32 & 0b00111111),
        _ => 0, // unreachable
    }
}

pub fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    unsafe {
        libc::free(owned_str.str.as_ptr() as *mut libc::c_void);
    }
    owned_str.str = CString::new("").unwrap();
    owned_str.byte_len = 0;
}

pub fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut offset = 0;

    while offset < ustr.byte_len {
        let char_validity = validate_utf8_char(ustr.str.as_bytes(), offset);
        offset = char_validity.next_offset;
        count += 1;
    }

    count
}

pub fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter {
        str: ustr.str.as_ptr(),
        remaining: ustr.byte_len,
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

    if (first_byte & 0b10000000) == 0 {
        return Utf8CharValidity {
            valid: true,
            next_offset: offset + 1,
        };
    }

    if (first_byte & 0b11100000) == 0b11000000 && offset + 1 < bytes.len() {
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
    }

    if (first_byte & 0b11110000) == 0b11110000 && offset + 2 < bytes.len() {
        let second_byte = bytes[offset + 1];
        let third_byte = bytes[offset + 2];
        if (second_byte & 0b11000000) == 0b10000000 && (third_byte & 0b11000000) == 0b10000000 {
            if (first_byte & 0b00001111) == 0b00000000 && (second_byte & 0b00111111) < 0b00100000 {
                return Utf8CharValidity {
                    valid: false,
                    next_offset: offset,
                };
            }
            if (first_byte == 0b11101101 && (second_byte >= 0b10100000 && second_byte <= 0b10111111)) {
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

    if (first_byte & 0b11111000) == 0b11111000 && offset + 3 < bytes.len() {
        let second_byte = bytes[offset + 1];
        let third_byte = bytes[offset + 2];
        let fourth_byte = bytes[offset + 3];
        if (second_byte & 0b11000000) == 0b10000000
            && (third_byte & 0b11000000) == 0b10000000
            && (fourth_byte & 0b11000000) == 0b10000000
        {
            if (first_byte & 0b00000111) == 0b00000000 && (second_byte & 0b00111111) < 0b00010000 {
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
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String {
            str: CString::new(bytes).unwrap(),
            byte_len: validity.valid_upto,
        }
    } else {
        Utf8String {
            str: CString::new("").unwrap(),
            byte_len: 0,
        }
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
    loop {
        if offset >= bytes.len() {
            break;
        }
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
    if bytes.is_empty() {
        return true;
    }
    let byte = bytes[0];
    (byte & 0b10000000) == 0 || (byte & 0b11100000) == 0b11000000
}

pub fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

pub fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.remaining == 0 {
        return Utf8Char {
            str: CString::new("").unwrap(),
            byte_len: 0,
        };
    }

    let mut offset = 0;
    while offset < iter.remaining {
        let char_validity = validate_utf8_char(iter.str.add(offset).as_bytes(), 0);
        if char_validity.valid {
            let char_len = char_validity.next_offset;
            iter.str = iter.str.add(char_len);
            iter.remaining -= char_len;
            return Utf8Char {
                str: CString::new(std::str::from_utf8(&iter.str.sub(char_len).as_bytes()[0..char_len])
                    .unwrap()).unwrap(),
                byte_len: char_len as u8,
            };
        }
        offset += 1;
    }

    Utf8Char {
        str: CString::new("").unwrap(),
        byte_len: 0,
    }
}

pub fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut buffer = Vec::with_capacity(bytes.len() * 3 + 1);
    let mut offset = 0;

    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);

        if char_validity.valid {
            let char_len = char_validity.next_offset - offset;
            buffer.extend_from_slice(&bytes[offset..offset + char_len]);
            offset += char_len;
        } else {
            buffer.extend_from_slice(b"\xEF\xBF\xBD"); // �
            offset += 1;
        }
    }

    buffer.push(0);
    OwnedUtf8String {
        str: unsafe { CString::from_raw(buffer.as_mut_ptr()) },
        byte_len: buffer.len() - 1,
    }
}

pub fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut offset = 0;
    let mut count = 0;
    while count <= char_index && offset < ustr.byte_len {
        let char_validity = validate_utf8_char(ustr.str.as_bytes(), offset);
        if !char_validity.valid {
            break;
        }
        offset = char_validity.next_offset;
        count += 1;
    }

    if count > char_index {
        next_utf8_char(&mut make_utf8_char_iter(ustr))
    } else {
        Utf8Char {
            str: CString::new("").unwrap(),
            byte_len: 0,
        }
    }
}
```