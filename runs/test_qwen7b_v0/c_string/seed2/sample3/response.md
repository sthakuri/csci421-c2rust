```rust
// Import necessary modules
use std::ffi::CStr;
use std::os::raw::c_char;
use std::ptr;

// Constants
pub const STRING_T_INDEXES_BUFFER_SIZE: usize = 512;
pub const STRING_T_SPACE_CHARS_ARR: &str = " \t\n\r";

// Type Definitions
pub type BoolT = bool;
#[derive(Clone)]
pub struct StringT {
    pub bytes: Vec<u8>,
    pub size: usize,
}
pub type StringTArray = Vec<StringT>;

// Helper function to convert &[u8] to *const c_char
fn slice_to_c_char(slice: &[u8]) -> *const c_char {
    slice.as_ptr() as *const c_char
}

// Helper function to convert *const c_char to &[u8]
fn c_char_to_slice(ptr: *const c_char, len: usize) -> &[u8] {
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

// Function Implementations
impl StringT {
    pub fn new(size: usize) -> Self {
        Self {
            bytes: vec![0; size],
            size,
        }
    }

    pub fn from_bytes(bytes: &str) -> Self {
        let bytes_vec: Vec<u8> = bytes.bytes().collect();
        Self {
            bytes: bytes_vec,
            size: bytes.len(),
        }
    }

    pub fn free(&self) {}
}

pub fn string_new(size: usize) -> StringT {
    StringT::new(size)
}

pub fn string_new_from_bytes(bytes: &str) -> StringT {
    StringT::from_bytes(bytes)
}

pub fn string_free(_str: StringT) {}

pub fn string_len(str: &StringT) -> usize {
    str.size
}

pub fn string_bytes(str: &StringT) -> &str {
    unsafe {
        let bytes_slice = c_char_to_slice(str.bytes.as_ptr() as *const c_char, str.size);
        std::str::from_utf8_unchecked(bytes_slice)
    }
}

pub fn string_eq(left: &StringT, right: &StringT) -> BoolT {
    left.bytes == right.bytes
}

pub fn string_copy(str: &StringT) -> StringT {
    StringT::from_bytes(string_bytes(str))
}

pub fn string_concat(first: &StringT, second: &StringT) -> StringT {
    let mut bytes = first.bytes.clone();
    bytes.extend(second.bytes.iter());
    StringT {
        bytes,
        size: first.size + second.size,
    }
}

pub fn string_substr(str: &StringT, pos: usize, len: usize) -> StringT {
    let substr_bytes = &str.bytes[pos..pos + len];
    StringT::from_bytes(std::str::from_utf8(substr_bytes).unwrap())
}

pub fn string_startswith(str: &StringT, prefix: &str) -> BoolT {
    str.bytes.starts_with(prefix.as_bytes())
}

pub fn string_endswith(str: &StringT, suffix: &str) -> BoolT {
    str.bytes.ends_with(suffix.as_bytes())
}

pub fn string_find(str: &StringT, chars: &str) -> Option<usize> {
    str.bytes.windows(chars.len()).position(|window| window == chars.as_bytes())
}

pub fn string_strip(str: &StringT) -> StringT {
    let trimmed_bytes = str.bytes.trim_matches(|byte| STRING_T_SPACE_CHARS_ARR.contains(byte as char));
    StringT::from_bytes(std::str::from_utf8(trimmed_bytes).unwrap())
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    let mut indexes: Vec<_> = str.bytes
        .iter()
        .enumerate()
        .filter_map(|(i, &byte)| if STRING_T_SPACE_CHARS_ARR.contains(byte as char) { Some(i) } else { None })
        .collect();

    if !indexes.is_empty() {
        indexes.push(str.bytes.len());
    }

    let mut count = 0;
    for i in 0..=indexes.len() {
        if i % 2 == 0 {
            count += 1;
        }
    }

    *arr_size = count;
    let mut result = Vec::with_capacity(count);

    for i in 0..count {
        let start = if i == 0 { 0 } else { indexes[i * 2 - 1] + 1 };
        let end = if i == count - 1 { str.bytes.len() } else { indexes[i * 2] };
        result.push(string_substr(str, start, end - start));
    }

    result
}

pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
    let mut indexes: Vec<_> = str.bytes
        .iter()
        .enumerate()
        .filter_map(|(i, &byte)| if split_chars.contains(byte as char) { Some(i) } else { None })
        .collect();

    if !indexes.is_empty() {
        indexes.push(str.bytes.len());
    }

    let mut count = 0;
    for i in 0..=indexes.len() {
        if i % 2 == 0 {
            count += 1;
        }
    }

    *arr_size = count;
    let mut result = Vec::with_capacity(count);

    for i in 0..count {
        let start = if i == 0 { 0 } else { indexes[i * 2 - 1] + 1 };
        let end = if i == count - 1 { str.bytes.len() } else { indexes[i * 2] };
        result.push(string_substr(str, start, end - start));
    }

    result
}

pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> StringT {
    let mut total_len = str_arr.iter().map(|s| s.size).sum::<usize>() + (space_chars.len() * (arr_size - 1));
    let mut result = StringT::new(total_len);

    let mut offset = 0;
    for s in str_arr.iter() {
        result.bytes[offset..offset + s.size].copy_from_slice(&s.bytes);
        offset += s.size;
        if offset < total_len {
            result.bytes[offset..offset + space_chars.len()].copy_from_slice(space_chars.as_bytes());
            offset += space_chars.len();
        }
    }

    result
}

pub fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.contains(byte as char)
}
```