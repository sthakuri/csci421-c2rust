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

fn utf8_char_from_c_str(c_str: &CString) -> Utf8Char {
    let byte_len = c_str.to_bytes().len() as u8;
    Utf8Char {
        str: c_str.clone(),
        byte_len,
    }
}

fn utf8_char_to_c_str(utf8_char: &Utf8Char) -> CString {
    utf8_char.str.clone()
}

fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    let mut valid = false;
    let mut next_offset = offset;

    if bytes.len() <= offset {
        return Utf8CharValidity { valid, next_offset };
    }

    match bytes[offset] {
        b if (b & 0b10000000) == 0b00000000 => {
            valid = true;
            next_offset = offset + 1;
        },
        b if (b & 0b11100000) == 0b11000000 && offset + 1 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 => {
            if !(b & 0b00011111) < 0b00000010 {
                valid = false;
                next_offset = offset;
            } else {
                valid = true;
                next_offset = offset + 2;
            }
        },
        b if (b & 0b11110000) == 0b11110000 && offset + 2 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 => {
            if ((b & 0b00001111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00100000) || (b & 0b00001111) == 0b00001101 && (bytes[offset + 1] & 0b00111111) >= 0b10100000 && (bytes[offset + 1] & 0b00111111) <= 0b10111111 {
                valid = false;
                next_offset = offset;
            } else {
                valid = true;
                next_offset = offset + 3;
            }
        },
        b if (b & 0b11111000) == 0b11111000 && offset + 3 < bytes.len() && (bytes[offset + 1] & 0b11000000) == 0b10000000 && (bytes[offset + 2] & 0b11000000) == 0b10000000 && (bytes[offset + 3] & 0b11000000) == 0b10000000 => {
            if ((b & 0b00000111) == 0b00000000 && (bytes[offset + 1] & 0b00111111) < 0b00010000) {
                valid = false;
                next_offset = offset;
            } else {
                valid = true;
                next_offset = offset + 4;
            }
        },
        _ => {}
    }

    Utf8CharValidity { valid, next_offset }
}

fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    let mut valid = true;
    let mut valid_upto = 0;

    if bytes.is_empty() {
        return Utf8Validity { valid, valid_upto };
    }

    let mut offset = 0;
    loop {
        if offset >= bytes.len() {
            break;
        }

        let char_validity = validate_utf8_char(bytes, offset);
        if !char_validity.valid {
            valid = false;
            break;
        }

        offset = char_validity.next_offset;
        valid_upto = offset;
    }

    Utf8Validity { valid, valid_upto }
}

fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let valid = validate_utf8(bytes).valid;
    let byte_len = if valid { bytes.len() } else { 0 };
    let str = CString::new(bytes).unwrap();

    Utf8String { str, byte_len }
}

fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut buffer = vec![0; bytes.len() * 3 + 1];
    let mut buffer_offset = 0;

    for b in bytes {
        let char_validity = validate_utf8_char(bytes, buffer_offset);
        if char_validity.valid {
            buffer.extend_from_slice(&bytes[buffer_offset..char_validity.next_offset]);
            buffer_offset = char_validity.next_offset;
        } else {
            buffer.extend_from_slice(&[0xEF, 0xBF, 0xBD]);
            buffer_offset += 1;
        }
    }

    buffer[buffer_offset] = 0;
    let byte_len = buffer_offset;
    let str = CString::from_vec_unchecked(buffer);

    OwnedUtf8String { str, byte_len }
}

fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    let byte_len = owned_str.byte_len;
    let str = owned_str.str.clone();

    Utf8String { str, byte_len }
}

fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    let str = CString::from_vec_unchecked(
        ustr.str
            .to_bytes()
            .get(byte_index..byte_index + byte_len)
            .unwrap_or(&[])
            .to_vec(),
    );

    let valid_upto = byte_len.min(ustr.byte_len);
    Utf8String { str, byte_len: valid_upto }
}

fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut count = 0;
    let mut offset = 0;

    while offset < ustr.byte_len {
        let char_validity = validate_utf8_char(ustr.str.to_bytes(), offset);
        offset = char_validity.next_offset;
        count += 1;
    }

    count
}

fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut offset = 0;
    let mut char_count = 0;

    while char_count <= char_index && offset < ustr.byte_len {
        let char_validity = validate_utf8_char(ustr.str.to_bytes(), offset);
        if char_validity.valid {
            char_count += 1;
            if char_count == char_index + 1 {
                let c_str = CString::from_vec_unchecked(
                    ustr.str
                        .to_bytes()
                        .get(offset..char_validity.next_offset)
                        .unwrap_or(&[]),
                );
                return utf8_char_from_c_str(&c_str);
            }
            offset = char_validity.next_offset;
        } else {
            offset += 1;
        }
    }

    Utf8Char {
        str: CString::new("").unwrap(),
        byte_len: 0,
    }
}

fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    bytes.is_empty() || (bytes[0] & 0b10000000) == 0 || (bytes[0] & 0b11100000) == 0b11100000
}

fn unicode_code_point(uchar: Utf8Char) -> u32 {
    let bytes = uchar.str.to_bytes();
    match bytes.len() {
        1 => bytes[0] as u32 & 0b01111111,
        2 => ((bytes[0] & 0b00011111) as u32) << 6 | ((bytes[1] & 0b00111111) as u32),
        3 => ((bytes[0] & 0b00001111) as u32) << 12 | ((bytes[1] & 0b00111111) as u32) << 6 | ((bytes[2] & 0b00111111) as u32),
        4 => ((bytes[0] & 0b00000111) as u32) << 18 | ((bytes[1] & 0b00111111) as u32) << 12 | ((bytes[2] & 0b00111111) as u32) << 6 | ((bytes[3] & 0b00111111) as u32),
        _ => 0,
    }
}

fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.offset >= iter.str.to_bytes().len() {
        return Utf8Char {
            str: CString::new("\0").unwrap(),
            byte_len: 0,
        };
    }

    let current_boundary = iter.str.to_bytes()[iter.offset..].as_ptr() as *const c_char;
    iter.offset += 1;

    let mut byte_len = 1;
    while !is_utf8_char_boundary(&iter.str.to_bytes()[iter.offset..]) {
        iter.offset += 1;
        byte_len += 1;
    }

    let c_str = CString::from_vec_unchecked(
        iter.str
            .to_bytes()
            .get(iter.offset - byte_len..iter.offset)
            .unwrap_or(&[])
            .to_vec(),
    );

    Utf8Char {
        str: c_str,
        byte_len: byte_len as u8,
    }
}

fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter {
        str: ustr.str,
        offset: 0,
    }
}

pub fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    owned_str.free();
}
```