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

// Helper function to convert Vec<u8> to &str safely
fn vec_to_str(vec: &Vec<u8>) -> &str {
    str::from_utf8(&vec).unwrap_or("")
}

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
        bytes: byte_vec.clone(),
        size: byte_vec.len(),
    }
}

pub fn string_free(_str: StringT) {
    // In Rust, memory management is handled by the ownership system, so no explicit free is needed.
}

pub fn string_len(str: &StringT) -> usize {
    str.size
}

pub fn string_bytes(str: &StringT) -> &str {
    vec_to_str(&str.bytes)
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
    let end_pos = pos + len.min(str.size - pos);
    StringT {
        bytes: str.bytes[pos..end_pos].to_vec(),
        size: len.min(str.size - pos),
    }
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
    let start_pos = str.bytes.iter().position(|&b| !string_t_is_space_char(b)).unwrap_or(0);
    let end_pos = str.bytes.iter().rposition(|&b| !string_t_is_space_char(b)).map_or(start_pos, |p| p + 1);
    StringT {
        bytes: str.bytes[start_pos..end_pos].to_vec(),
        size: end_pos - start_pos,
    }
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    let mut start_pos = 0;
    let mut str_count = 0;
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];

    while start_pos < str.size {
        if string_t_is_space_char(str.bytes[start_pos]) {
            start_pos += 1;
            continue;
        }
        let mut end_pos = start_pos;
        while end_pos < str.size && !string_t_is_space_char(str.bytes[end_pos]) {
            end_pos += 1;
        }
        if start_pos < end_pos {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = end_pos;
            str_count += 1;
        }
        start_pos = end_pos;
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
    let split_bytes = split_chars.as_bytes();
    let split_len = split_bytes.len();
    let mut start_pos = 0;
    let mut str_count = 0;
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];

    while start_pos < str.size {
        let mut end_pos = start_pos;
        while end_pos + split_len <= str.size && &str.bytes[end_pos..end_pos + split_len] != split_bytes {
            end_pos += 1;
        }
        if start_pos < end_pos {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = end_pos;
            str_count += 1;
        }
        if end_pos + split_len > str.size {
            break;
        }
        start_pos = end_pos + split_len;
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
    let mut str_size = 0;
    for str in str_arr.iter().take(arr_size) {
        str_size += str.size;
    }
    str_size += space_chars.len() * (arr_size.saturating_sub(1));

    let mut join_str = StringT {
        bytes: Vec::with_capacity(str_size),
        size: str_size,
    };

    for (i, str) in str_arr.iter().enumerate().take(arr_size) {
        join_str.bytes.extend_from_slice(&str.bytes);
        if i < arr_size - 1 {
            join_str.bytes.extend_from_slice(space_chars.as_bytes());
        }
    }

    join_str
}

pub fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}
```

This translation provides a safe, idiomatic Rust version of the original C code, adhering to the given constraints and rules. Each function has been implemented to match the behavior of its C counterpart, using Rust's standard library features and ownership model.