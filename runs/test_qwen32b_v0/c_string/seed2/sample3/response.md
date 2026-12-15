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
    let bytes_vec = bytes.to_owned().into_bytes();
    StringT {
        bytes: bytes_vec.clone(),
        size: bytes_vec.len(),
    }
}

pub fn string_free(_str: StringT) {
    // In Rust, memory management is handled by the ownership system, so no explicit free is needed.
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
    str.bytes.starts_with(prefix.as_bytes())
}

pub fn string_endswith(str: &StringT, suffix: &str) -> BoolT {
    str.bytes.ends_with(suffix.as_bytes())
}

pub fn string_find(str: &StringT, chars: &str) -> Option<usize> {
    let chars_bytes = chars.as_bytes();
    if chars_bytes.is_empty() {
        return Some(0);
    }
    for pos in 0..=str.size - chars_bytes.len() {
        if &str.bytes[pos..pos + chars_bytes.len()] == chars_bytes {
            return Some(pos);
        }
    }
    None
}

pub fn string_strip(str: &StringT) -> StringT {
    let start_pos = str.bytes.iter().position(|&b| !string_t_is_space_char(b)).unwrap_or(0);
    let end_pos = str.bytes.iter().rposition(|&b| !string_t_is_space_char(b)).map_or(start_pos, |p| p + 1);
    string_substr(str, start_pos, end_pos - start_pos)
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    let mut str_count = 0;
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE * 2];
    let bytes = &str.bytes;

    if str.size == 0 {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut start_pos = 0;
    for pos in 0..str.size {
        if string_t_is_space_char(bytes[pos]) {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;
            while pos < str.size && string_t_is_space_char(bytes[pos]) {
                start_pos = pos + 1;
                pos += 1;
            }
            str_count += 1;
        } else {
            start_pos = pos + 1;
        }
    }
    if start_pos < str.size {
        indexes[str_count * 2] = start_pos;
        indexes[str_count * 2 + 1] = str.size;
        str_count += 1;
    }

    let mut str_arr = Vec::with_capacity(str_count);
    for idx in 0..str_count {
        let sub_str_start_pos = indexes[idx * 2];
        let sub_str_end_pos = indexes[idx * 2 + 1];
        str_arr.push(string_substr(str, sub_str_start_pos, sub_str_end_pos - sub_str_start_pos));
    }
    *arr_size = str_count;
    str_arr
}

pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
    let mut str_count = 0;
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE * 2];
    let split_bytes = split_chars.as_bytes();
    let bytes = &str.bytes;

    if str.size <= split_bytes.len() {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut start_pos = 0;
    for pos in 0..=str.size - split_bytes.len() {
        if &bytes[pos..pos + split_bytes.len()] == split_bytes {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;
            start_pos = pos + split_bytes.len();
            str_count += 1;
        }
    }
    if start_pos < str.size {
        indexes[str_count * 2] = start_pos;
        indexes[str_count * 2 + 1] = str.size;
        str_count += 1;
    }

    let mut str_arr = Vec::with_capacity(str_count);
    for idx in 0..str_count {
        let sub_str_start_pos = indexes[idx * 2];
        let sub_str_end_pos = indexes[idx * 2 + 1];
        str_arr.push(string_substr(str, sub_str_start_pos, sub_str_end_pos - sub_str_start_pos));
    }
    *arr_size = str_count;
    str_arr
}

pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> StringT {
    if arr_size == 0 {
        return new_string(0);
    }

    let space_len = space_chars.len();
    let mut str_size = space_len * (arr_size - 1);
    for s in str_arr.iter().take(arr_size) {
        str_size += s.size;
    }

    let mut join_bytes = Vec::with_capacity(str_size);
    for (i, s) in str_arr.iter().enumerate().take(arr_size) {
        join_bytes.extend(s.bytes.iter());
        if i < arr_size - 1 {
            join_bytes.extend(space_chars.as_bytes());
        }
    }

    StringT {
        bytes: join_bytes,
        size: str_size,
    }
}
```

This Rust code replicates the behavior of the provided C code, using idiomatic Rust constructs and adhering to the constraints given. It handles memory management safely without the need for manual allocation or deallocation.