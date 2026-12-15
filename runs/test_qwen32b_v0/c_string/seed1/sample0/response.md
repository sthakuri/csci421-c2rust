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

// Helper function to check if a byte is a space character
fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}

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
        bytes: bytes_vec.clone(),
        size: bytes_vec.len(),
    }
}

pub fn string_free(_str: StringT) {
    // In Rust, memory is automatically managed, so we don't need to explicitly free it.
}

pub fn string_len(str: &StringT) -> usize {
    str.size
}

pub fn string_bytes(str: &StringT) -> &str {
    str::from_utf8(&str.bytes).expect("Invalid UTF-8 sequence")
}

pub fn string_eq(left: &StringT, right: &StringT) -> BoolT {
    left.bytes == right.bytes
}

pub fn string_copy(str: &StringT) -> StringT {
    str.clone()
}

pub fn string_concat(first: &StringT, second: &StringT) -> StringT {
    let mut new_bytes = first.bytes.clone();
    new_bytes.extend(second.bytes.iter());
    StringT {
        bytes: new_bytes,
        size: first.size + second.size,
    }
}

pub fn string_substr(str: &StringT, pos: usize, len: usize) -> StringT {
    let end_pos = pos + len;
    if end_pos > str.size {
        panic!("Substring out of bounds");
    }
    StringT {
        bytes: str.bytes[pos..end_pos].to_vec(),
        size: len,
    }
}

pub fn string_startswith(str: &StringT, prefix: &str) -> BoolT {
    let prefix_bytes = prefix.as_bytes();
    if str.size < prefix_bytes.len() {
        return false;
    }
    &str.bytes[..prefix_bytes.len()] == prefix_bytes
}

pub fn string_endswith(str: &StringT, suffix: &str) -> BoolT {
    let suffix_bytes = suffix.as_bytes();
    if str.size < suffix_bytes.len() {
        return false;
    }
    &str.bytes[str.size - suffix_bytes.len()..] == suffix_bytes
}

pub fn string_find(str: &StringT, chars: &str) -> Option<usize> {
    if chars.is_empty() {
        return Some(0);
    }
    let chars_bytes = chars.as_bytes();
    for pos in 0..=str.size - chars_bytes.len() {
        if &str.bytes[pos..pos + chars_bytes.len()] == chars_bytes {
            return Some(pos);
        }
    }
    None
}

pub fn string_strip(str: &StringT) -> StringT {
    let mut start_pos = 0;
    while start_pos < str.size && string_t_is_space_char(str.bytes[start_pos]) {
        start_pos += 1;
    }
    let mut end_pos = str.size;
    while end_pos > start_pos && string_t_is_space_char(str.bytes[end_pos - 1]) {
        end_pos -= 1;
    }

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

    let mut indexes = Vec::new();
    let mut start_pos = 0;
    let mut pos = 0;
    while pos < str.size {
        if string_t_is_space_char(str.bytes[pos]) {
            indexes.push(start_pos);
            indexes.push(pos);
            while pos < str.size && string_t_is_space_char(str.bytes[pos]) {
                pos += 1;
            }
            start_pos = pos;
        } else {
            pos += 1;
        }
    }
    if pos != start_pos {
        indexes.push(start_pos);
        indexes.push(pos);
    }

    *arr_size = indexes.len() / 2;
    let mut str_arr = Vec::with_capacity(*arr_size);
    for i in 0..*arr_size {
        let start = indexes[i * 2];
        let end = indexes[i * 2 + 1];
        str_arr.push(string_substr(str, start, end - start));
    }

    str_arr
}

pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
    if split_chars.is_empty() || str.size <= split_chars.len() {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let split_bytes = split_chars.as_bytes();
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
    if pos != start_pos {
        indexes.push(start_pos);
        indexes.push(pos);
    }

    *arr_size = indexes.len() / 2;
    let mut str_arr = Vec::with_capacity(*arr_size);
    for i in 0..*arr_size {
        let start = indexes[i * 2];
        let end = indexes[i * 2 + 1];
        str_arr.push(string_substr(str, start, end - start));
    }

    str_arr
}

pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> StringT {
    if arr_size == 0 {
        return new_string(0);
    }

    let mut str_size = space_chars.len() * (arr_size - 1);
    for s in str_arr {
        str_size += s.size;
    }

    let mut join_bytes = Vec::with_capacity(str_size);
    for i in 0..arr_size {
        join_bytes.extend(str_arr[i].bytes.iter());
        if i != arr_size - 1 {
            join_bytes.extend(space_chars.as_bytes());
        }
    }

    StringT {
        bytes: join_bytes,
        size: str_size,
    }
}
```

This translation maintains the functionality of the C code in idiomatic Rust, avoiding the use of `unsafe` and leveraging Rust's memory management and safety features. Each function is implemented to behave as closely as possible to its C counterpart while adhering to Rust's conventions and best practices.