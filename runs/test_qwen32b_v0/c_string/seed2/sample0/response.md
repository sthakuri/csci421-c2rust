### FILE: src/string_t.rs
```rust
// Import necessary modules
use std::str;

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

// Function Declarations
pub fn new_string(size: usize) -> StringT {
    StringT {
        bytes: vec![0; size],
        size,
    }
}

pub fn new_string_from_bytes(bytes: &str) -> StringT {
    let byte_vec = bytes.as_bytes().to_vec();
    StringT {
        bytes: byte_vec,
        size: bytes.len(),
    }
}

pub fn string_free(_str: StringT) {
    // In Rust, memory management is handled by the ownership system.
    // The memory will be automatically freed when `_str` goes out of scope.
}

pub fn string_len(str: &StringT) -> usize {
    str.size
}

pub fn string_bytes(str: &StringT) -> &str {
    str::from_utf8(&str.bytes).unwrap_or("")
}

pub fn string_eq(left: &StringT, right: &StringT) -> BoolT {
    left.bytes == right.bytes
}

pub fn string_copy(str: &StringT) -> StringT {
    str.clone()
}

pub fn string_concat(first: &StringT, second: &StringT) -> StringT {
    let mut bytes = first.bytes.clone();
    bytes.extend(second.bytes.iter().cloned());
    StringT {
        bytes,
        size: first.size + second.size,
    }
}

pub fn string_substr(str: &StringT, pos: usize, len: usize) -> StringT {
    let end = pos + len;
    if end > str.size {
        panic!("substring out of bounds");
    }
    StringT {
        bytes: str.bytes[pos..end].to_vec(),
        size: len,
    }
}

pub fn string_startswith(str: &StringT, prefix: &str) -> BoolT {
    if str.size < prefix.len() {
        return false;
    }
    str.bytes.starts_with(prefix.as_bytes())
}

pub fn string_endswith(str: &StringT, suffix: &str) -> BoolT {
    if str.size < suffix.len() {
        return false;
    }
    str.bytes.ends_with(suffix.as_bytes())
}

pub fn string_find(str: &StringT, chars: &str) -> Option<usize> {
    if chars.is_empty() {
        return Some(0);
    }
    str.bytes.windows(chars.len()).position(|window| window == chars.as_bytes())
}

pub fn string_strip(str: &StringT) -> StringT {
    let start_pos = str.bytes.iter().position(|&byte| !string_t_is_space_char(byte)).unwrap_or(0);
    let end_pos = str.bytes.iter().rposition(|&byte| !string_t_is_space_char(byte)).unwrap_or(0) + 1;
    if start_pos >= end_pos {
        return string_copy(str);
    }
    string_substr(str, start_pos, end_pos - start_pos)
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    if str.size == 0 {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut str_count = 0;
    let mut start_pos = 0;
    let mut pos = 0;

    while pos < str.size {
        if string_t_is_space_char(str.bytes[pos]) {
            let mut end_pos = pos;
            while end_pos < str.size && string_t_is_space_char(str.bytes[end_pos]) {
                end_pos += 1;
            }
            if start_pos < end_pos {
                str_count += 1;
            }
            start_pos = end_pos;
            pos = end_pos;
        } else {
            pos += 1;
        }
    }
    if start_pos < pos {
        str_count += 1;
    }

    *arr_size = str_count;
    let mut str_arr = Vec::with_capacity(str_count);

    start_pos = 0;
    pos = 0;
    while pos < str.size {
        if string_t_is_space_char(str.bytes[pos]) {
            let mut end_pos = pos;
            while end_pos < str.size && string_t_is_space_char(str.bytes[end_pos]) {
                end_pos += 1;
            }
            if start_pos < end_pos {
                str_arr.push(string_substr(str, start_pos, end_pos - start_pos));
            }
            start_pos = end_pos;
            pos = end_pos;
        } else {
            pos += 1;
        }
    }
    if start_pos < pos {
        str_arr.push(string_substr(str, start_pos, pos - start_pos));
    }

    str_arr
}

pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
    if str.size <= split_chars.len() {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut str_count = 0;
    let mut start_pos = 0;
    let mut pos = 0;
    let split_bytes = split_chars.as_bytes();

    while pos < str.size - split_chars.len() {
        if str.bytes[pos..pos + split_chars.len()] == split_bytes[..] {
            if start_pos < pos {
                str_count += 1;
            }
            start_pos = pos + split_chars.len();
            pos += split_chars.len();
        } else {
            pos += 1;
        }
    }
    if start_pos < str.size {
        str_count += 1;
    }

    *arr_size = str_count;
    let mut str_arr = Vec::with_capacity(str_count);

    start_pos = 0;
    pos = 0;
    while pos < str.size - split_chars.len() {
        if str.bytes[pos..pos + split_chars.len()] == split_bytes[..] {
            if start_pos < pos {
                str_arr.push(string_substr(str, start_pos, pos - start_pos));
            }
            start_pos = pos + split_chars.len();
            pos += split_chars.len();
        } else {
            pos += 1;
        }
    }
    if start_pos < str.size {
        str_arr.push(string_substr(str, start_pos, str.size - start_pos));
    }

    str_arr
}

pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> StringT {
    let mut str_size = space_chars.len() * (arr_size - 1); // for space chars
    for s in str_arr {
        str_size += s.size;
    }

    let mut bytes = Vec::with_capacity(str_size);
    for (i, s) in str_arr.iter().enumerate() {
        bytes.extend(s.bytes.iter().cloned());
        if i != arr_size - 1 {
            bytes.extend(space_chars.as_bytes().iter().cloned());
        }
    }

    StringT {
        bytes,
        size: str_size,
    }
}

pub fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}
```

This Rust code translates the C code into idiomatic Rust, maintaining the same interface and behavior while adhering to Rust's safety guarantees. It avoids manual memory management and leverages Rust's ownership and borrowing system to handle strings and their operations.