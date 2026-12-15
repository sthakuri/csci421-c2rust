### FILE: src/string_t.rs
```rust
// Import necessary modules
use crate::{string_t};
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
    let bytes_vec = bytes.as_bytes().to_vec();
    StringT {
        bytes: bytes_vec,
        size: bytes.len(),
    }
}

pub fn string_free(_str: StringT) {
    // In Rust, memory is managed automatically, so no explicit free is needed.
}

pub fn string_len(str: &StringT) -> usize {
    str.size
}

pub fn string_bytes(str: &StringT) -> &str {
    std::str::from_utf8(&str.bytes).unwrap_or("")
}

pub fn string_eq(left: &StringT, right: &StringT) -> BoolT {
    left.bytes == right.bytes
}

pub fn string_copy(str: &StringT) -> StringT {
    str.clone()
}

pub fn string_concat(first: &StringT, second: &StringT) -> StringT {
    let mut new_bytes = first.bytes.clone();
    new_bytes.extend_from_slice(&second.bytes);
    StringT {
        bytes: new_bytes,
        size: first.size + second.size,
    }
}

pub fn string_substr(str: &StringT, pos: usize, len: usize) -> StringT {
    let end_pos = std::cmp::min(pos + len, str.size);
    StringT {
        bytes: str.bytes[pos..end_pos].to_vec(),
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
    let char_bytes = chars.as_bytes();
    for pos in 0..=str.size - char_bytes.len() {
        if &str.bytes[pos..pos + char_bytes.len()] == char_bytes {
            return Some(pos);
        }
    }
    None
}

pub fn string_strip(str: &StringT) -> StringT {
    let start_pos = str.bytes.iter().position(|&b| !string_t_is_space_char(b)).unwrap_or(0);
    let end_pos = str.bytes.iter().rposition(|&b| !string_t_is_space_char(b)).map_or(0, |p| p + 1);
    string_substr(str, start_pos, end_pos - start_pos)
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    if str.size == 0 {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut indexes = Vec::new();
    let mut start_pos = 0;
    let mut pos = 0;

    while pos < str.size {
        if string_t_is_space_char(str.bytes[pos]) {
            let mut end_pos = pos;
            while end_pos < str.size && string_t_is_space_char(str.bytes[end_pos]) {
                end_pos += 1;
            }
            indexes.push(start_pos);
            indexes.push(end_pos);
            start_pos = end_pos;
        }
        pos += 1;
    }

    if start_pos < str.size {
        indexes.push(start_pos);
        indexes.push(str.size);
    }

    let mut str_arr = Vec::new();
    for i in (0..indexes.len()).step_by(2) {
        str_arr.push(string_substr(str, indexes[i], indexes[i + 1] - indexes[i]));
    }

    *arr_size = str_arr.len();
    str_arr
}

pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
    let split_bytes = split_chars.as_bytes();
    if str.size <= split_bytes.len() {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut indexes = Vec::new();
    let mut start_pos = 0;
    let mut pos = 0;

    while pos <= str.size - split_bytes.len() {
        if &str.bytes[pos..pos + split_bytes.len()] == split_bytes {
            indexes.push(start_pos);
            indexes.push(pos);
            start_pos = pos + split_bytes.len();
            pos += split_bytes.len();
        } else {
            pos += 1;
        }
    }

    if start_pos < str.size {
        indexes.push(start_pos);
        indexes.push(str.size);
    }

    let mut str_arr = Vec::new();
    for i in (0..indexes.len()).step_by(2) {
        str_arr.push(string_substr(str, indexes[i], indexes[i + 1] - indexes[i]));
    }

    *arr_size = str_arr.len();
    str_arr
}

pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> StringT {
    if arr_size == 0 {
        return new_string(0);
    }

    let space_bytes = space_chars.as_bytes();
    let mut str_size = space_bytes.len() * (arr_size - 1);
    for s in str_arr {
        str_size += s.size;
    }

    let mut join_bytes = Vec::with_capacity(str_size);
    for (i, s) in str_arr.iter().enumerate() {
        join_bytes.extend_from_slice(&s.bytes);
        if i < arr_size - 1 {
            join_bytes.extend_from_slice(space_bytes);
        }
    }

    StringT {
        bytes: join_bytes,
        size: str_size,
    }
}

pub fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}
```

This Rust code implements the functionality of the provided C code while adhering to Rust's safety guarantees and idioms. Each function is translated to match the behavior of its C counterpart without using `unsafe` code.