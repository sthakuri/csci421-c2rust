### FILE: src/string_t.rs
```rust
// Import necessary modules
use crate::string_t;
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
    // In Rust, memory management is handled by the ownership system, so no need to explicitly free memory.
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
    if pos + len > str.size {
        panic!("Position and length out of bounds");
    }
    StringT {
        bytes: str.bytes[pos..pos + len].to_vec(),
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
    std::str::from_utf8(&str.bytes)
        .unwrap_or("")
        .find(chars)
}

pub fn string_strip(str: &StringT) -> StringT {
    let trimmed_str = std::str::from_utf8(&str.bytes)
        .unwrap_or("")
        .trim_matches(|c| STRING_T_SPACE_CHARS_ARR.contains(c));
    new_string_from_bytes(trimmed_str)
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    let s = std::str::from_utf8(&str.bytes).unwrap_or("");
    let parts: Vec<&str> = s.split_whitespace().collect();
    *arr_size = parts.len();
    parts.iter().map(|&part| new_string_from_bytes(part)).collect()
}

pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
    let s = std::str::from_utf8(&str.bytes).unwrap_or("");
    let parts: Vec<&str> = s.split(split_chars).collect();
    *arr_size = parts.len();
    parts.iter().map(|&part| new_string_from_bytes(part)).collect()
}

pub fn string_join_arr(str_arr: &StringTArray, _arr_size: usize, space_chars: &str) -> StringT {
    let mut joined_str = String::new();
    for (i, s) in str_arr.iter().enumerate() {
        joined_str.push_str(std::str::from_utf8(&s.bytes).unwrap_or(""));
        if i != str_arr.len() - 1 {
            joined_str.push_str(space_chars);
        }
    }
    new_string_from_bytes(&joined_str)
}

pub fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}
```

This Rust code provides safe implementations of the functions declared in the C header file, adhering to the rules specified. It uses Rust's standard library for string manipulation and memory management, ensuring safety without using `unsafe` code.