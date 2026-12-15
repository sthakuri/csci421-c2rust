### FILE: src/utf8.rs

```rust
use std::ffi::CStr;
use std::os::raw::c_char;
use std::ptr;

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
    pub current_offset: usize,
}

fn validate_utf8_char(bytes: &[u8], offset: usize) -> Utf8CharValidity {
    if offset >= bytes.len() {
        return Utf8CharValidity { valid: false, next_offset: offset };
    }

    let b = bytes[offset];
    if (b & 0b10000000) == 0 {
        return Utf8CharValidity { valid: true, next_offset: offset + 1 };
    }

    if (b & 0b11100000) == 0b11000000 {
        if offset + 1 >= bytes.len() {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        let b2 = bytes[offset + 1];
        if (b2 & 0b11000000) != 0b10000000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        if (b & 0b00011111) < 0b00000010 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        return Utf8CharValidity { valid: true, next_offset: offset + 2 };
    }

    if (b & 0b11110000) == 0b11110000 {
        if offset + 2 >= bytes.len() {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        let b2 = bytes[offset + 1];
        let b3 = bytes[offset + 2];
        if (b2 & 0b11000000) != 0b10000000 || (b3 & 0b11000000) != 0b10000000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        if (b & 0b00001111) == 0b00000000 && (b2 & 0b00111111) < 0b00100000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        if (b == 0b11101101 && b2 >= 0b10100000 && b2 <= 0b10111111) {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        return Utf8CharValidity { valid: true, next_offset: offset + 3 };
    }

    if (b & 0b11111000) == 0b11111000 {
        if offset + 3 >= bytes.len() {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        let b2 = bytes[offset + 1];
        let b3 = bytes[offset + 2];
        let b4 = bytes[offset + 3];
        if (b2 & 0b11000000) != 0b10000000 || (b3 & 0b11000000) != 0b10000000 || (b4 & 0b11000000) != 0b10000000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        if (b & 0b00000111) == 0b00000000 && (b2 & 0b00111111) < 0b00010000 {
            return Utf8CharValidity { valid: false, next_offset: offset };
        }
        return Utf8CharValidity { valid: true, next_offset: offset + 4 };
    }

    Utf8CharValidity { valid: false, next_offset: offset }
}

fn validate_utf8(bytes: &[u8]) -> Utf8Validity {
    if bytes.is_empty() {
        return Utf8Validity { valid: false, valid_upto: 0 };
    }

    let mut offset = 0;
    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if !char_validity.valid {
            return Utf8Validity { valid: false, valid_upto: offset };
        }
        offset = char_validity.next_offset;
    }

    Utf8Validity { valid: true, valid_upto: offset }
}

fn make_utf8_string(bytes: &[u8]) -> Utf8String {
    let validity = validate_utf8(bytes);
    if validity.valid {
        Utf8String {
            str: String::from_utf8_lossy(bytes).into_owned(),
            byte_len: validity.valid_upto,
        }
    } else {
        Utf8String {
            str: String::new(),
            byte_len: 0,
        }
    }
}

fn make_utf8_string_lossy(bytes: &[u8]) -> OwnedUtf8String {
    let mut buffer = Vec::with_capacity(bytes.len() * 3 + 1);
    let mut buffer_offset = 0;
    let mut offset = 0;

    while offset < bytes.len() {
        let char_validity = validate_utf8_char(bytes, offset);
        if char_validity.valid {
            let char_len = char_validity.next_offset - offset;
            buffer.extend_from_slice(&bytes[offset..offset + char_len]);
            buffer_offset += char_len;
            offset = char_validity.next_offset;
        } else {
            buffer.extend(b"\xEF\xBF\xBD");
            offset += 1;
        }
    }

    buffer.push(0);

    OwnedUtf8String {
        str: unsafe { String::from_raw_parts(buffer.as_mut_ptr(), buffer_offset, buffer.capacity()) },
        byte_len: buffer_offset,
    }
}

fn free_owned_utf8_string(owned_str: &mut OwnedUtf8String) {
    unsafe {
        drop(String::from_raw_parts(
            owned_str.str.as_mut_ptr(),
            owned_str.byte_len,
            owned_str.str.capacity(),
        ));
    }
    owned_str.str.clear();
    owned_str.byte_len = 0;
}

fn as_utf8_string(owned_str: &OwnedUtf8String) -> Utf8String {
    Utf8String {
        str: owned_str.str.clone(),
        byte_len: owned_str.byte_len,
    }
}

fn next_utf8_char(iter: &mut Utf8CharIter) -> Utf8Char {
    if iter.current_offset >= iter.str.len() {
        return Utf8Char {
            str: iter.str.clone(),
            byte_len: 0,
        };
    }

    let start_offset = iter.current_offset;
    let mut byte_len = 1;

    while iter.current_offset + byte_len < iter.str.len() {
        if is_utf8_char_boundary(&iter.str[start_offset + byte_len..=start_offset + byte_len]) {
            break;
        }
        byte_len += 1;
    }

    iter.current_offset += byte_len;

    Utf8Char {
        str: iter.str[start_offset..start_offset + byte_len].to_string(),
        byte_len: byte_len as u8,
    }
}

fn utf8_char_count(ustr: Utf8String) -> usize {
    let mut iter = make_utf8_char_iter(ustr);
    let mut count = 0;

    while next_utf8_char(&mut iter).byte_len != 0 {
        count += 1;
    }

    count
}

fn make_utf8_char_iter(ustr: Utf8String) -> Utf8CharIter {
    Utf8CharIter {
        str: ustr.str.clone(),
        current_offset: 0,
    }
}

fn is_utf8_char_boundary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }

    let b = bytes[0];
    b <= 0b01111111 || (b >= 0b11000000 && b <= 0b11101111)
}

fn nth_utf8_char(ustr: Utf8String, char_index: usize) -> Utf8Char {
    let mut iter = make_utf8_char_iter(ustr);
    let mut remaining_chars = char_index;

    while remaining_chars > 0 {
        let ch = next_utf8_char(&mut iter);
        if ch.byte_len == 0 {
            return Utf8Char {
                str: "".to_string(),
                byte_len: 0,
            };
        }
        remaining_chars -= 1;
    }

    next_utf8_char(&mut iter)
}

fn slice_utf8_string(ustr: Utf8String, byte_index: usize, byte_len: usize) -> Utf8String {
    if byte_index >= ustr.byte_len {
        return Utf8String {
            str: "\0".to_string(),
            byte_len: 0,
        };
    }

    let excl_end_byte_index = byte_index.saturating_add(byte_len);
    if excl_end_byte_index > ustr.byte_len {
        excl_end_byte_index = ustr.byte_len;
    }

    let start_char_boundary = is_utf8_char_boundary(&ustr.str[byte_index..=byte_index]);
    let end_char_boundary = is_utf8_char_boundary(&ustr.str[excl_end_byte_index..=excl_end_byte_index]);

    if start_char_boundary && end_char_boundary {
        let slice = &ustr.str[byte_index..excl_end_byte_index];
        return Utf8String {
            str: slice.to_string(),
            byte_len: excl_end_byte_index - byte_index,
        };
    }

    Utf8String {
        str: "".to_string(),
        byte_len: 0,
    }
}

fn unicode_code_point(uchar: Utf8Char) -> u32 {
    match uchar.byte_len {
        1 => (uchar.str.chars().next().unwrap() as u32) & 0b01111111,
        2 => ((uchar.str.chars().nth(0).unwrap() as u32 & 0b00011111) << 6)
            | (uchar.str.chars().nth(1).unwrap() as u32 & 0b00111111),
        3 => ((uchar.str.chars().nth(0).unwrap() as u32 & 0b00001111) << 12)
            | ((uchar.str.chars().nth(1).unwrap() as u32 & 0b00111111) << 6)
            | (uchar.str.chars().nth(2).unwrap() as u32 & 0b00111111),
        4 => ((uchar.str.chars().nth(0).unwrap() as u32 & 0b00000111) << 18)
            | ((uchar.str.chars().nth(1).unwrap() as u32 & 0b00111111) << 12)
            | ((uchar.str.chars().nth(2).unwrap() as u32 & 0b00111111) << 6)
            | (uchar.str.chars().nth(3).unwrap() as u32 & 0b00111111),
        _ => 0,
    }
}
```