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
    let bytes_vec = bytes.as_bytes().to_vec();
    StringT {
        bytes: bytes_vec,
        size: bytes.len(),
    }
}

pub fn string_free(_str: StringT) {
    // In Rust, memory is managed automatically, so no need to explicitly free memory.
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
    new_bytes.extend_from_slice(&second.bytes);
    StringT {
        bytes: new_bytes,
        size: first.size + second.size,
    }
}

pub fn string_substr(str: &StringT, pos: usize, len: usize) -> StringT {
    if pos + len > str.size {
        panic!("Substring out of bounds");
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
    let chars_bytes = chars.as_bytes();
    str.bytes.windows(chars_bytes.len()).position(|window| window == chars_bytes)
}

pub fn string_strip(str: &StringT) -> StringT {
    let trimmed = str::from_utf8(&str.bytes).unwrap_or("").trim_matches(STRING_T_SPACE_CHARS_ARR.chars());
    new_string_from_bytes(trimmed)
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    let mut str_count = 0;
    let mut start_pos = 0;
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];

    let str_bytes = &str.bytes;
    let space_chars = STRING_T_SPACE_CHARS_ARR.as_bytes();

    for (pos, byte) in str_bytes.iter().enumerate() {
        if space_chars.contains(byte) {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;
            for _ in pos..str_bytes.len() {
                if !space_chars.contains(&str_bytes[pos]) {
                    break;
                }
            }
            start_pos = pos + 1;
            str_count += 1;
        }
    }

    if start_pos < str_bytes.len() {
        indexes[str_count * 2] = start_pos;
        indexes[str_count * 2 + 1] = str_bytes.len();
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
    let mut start_pos = 0;
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];

    let str_bytes = &str.bytes;
    let split_chars_bytes = split_chars.as_bytes();

    for pos in 0..=str_bytes.len() - split_chars_bytes.len() {
        if &str_bytes[pos..pos + split_chars_bytes.len()] == split_chars_bytes {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;
            start_pos = pos + split_chars_bytes.len();
            str_count += 1;
        }
    }

    if start_pos < str_bytes.len() {
        indexes[str_count * 2] = start_pos;
        indexes[str_count * 2 + 1] = str_bytes.len();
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
    for s in str_arr.iter().take(arr_size) {
        str_size += s.size;
    }
    str_size += space_chars.len() * (arr_size - 1);

    let mut join_str = new_string(str_size);
    let mut offset = 0;
    for (idx, s) in str_arr.iter().enumerate().take(arr_size) {
        join_str.bytes[offset..offset + s.size].copy_from_slice(&s.bytes);
        offset += s.size;
        if idx != arr_size - 1 {
            join_str.bytes[offset..offset + space_chars.len()].copy_from_slice(space_chars.as_bytes());
            offset += space_chars.len();
        }
    }

    join_str
}

pub fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}
```

This Rust translation maintains the interface and behavior of the original C code while adhering to Rust's safety guarantees and idioms.