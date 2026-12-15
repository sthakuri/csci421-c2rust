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
    let size = bytes.len();
    StringT {
        bytes: bytes.as_bytes().to_vec(),
        size,
    }
}

pub fn string_free(_str: StringT) {
    // In Rust, memory management is handled automatically by the ownership system,
    // so there's no need to explicitly free memory.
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
    if chars_bytes.is_empty() {
        return Some(0);
    }
    str.bytes.windows(chars_bytes.len()).position(|window| window == chars_bytes)
}

pub fn string_strip(str: &StringT) -> StringT {
    let start_pos = str.bytes.iter().position(|&b| !string_t_is_space_char(b)).unwrap_or(0);
    let end_pos = str.bytes.iter().rposition(|&b| !string_t_is_space_char(b)).map_or(start_pos, |p| p + 1);
    string_substr(str, start_pos, end_pos - start_pos)
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    let mut str_count = 0;
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE * 2];

    if str.size == 0 {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut start_pos = 0;
    let mut pos = 0;
    while pos < str.size {
        if string_t_is_space_char(str.bytes[pos]) {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;

            while pos < str.size && string_t_is_space_char(str.bytes[pos]) {
                pos += 1;
            }

            start_pos = pos;
            str_count += 1;
        } else {
            pos += 1;
        }
    }
    if pos != start_pos {
        indexes[str_count * 2] = start_pos;
        indexes[str_count * 2 + 1] = pos;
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
    let split_str = new_string_from_bytes(split_chars);

    if str.size <= split_str.size {
        *arr_size = 1;
        return vec![string_copy(str)];
    }

    let mut start_pos = 0;
    let mut pos = 0;
    while pos < str.size - split_str.size {
        let sub_str = string_substr(str, pos, split_str.size);
        if string_eq(&sub_str, &split_str) {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;
            start_pos = pos + split_str.size;

            str_count += 1;
            pos += split_str.size;
        } else {
            pos += 1;
        }
    }
    if pos != start_pos {
        indexes[str_count * 2] = start_pos;
        indexes[str_count * 2 + 1] = pos + 1;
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

pub fn string_join_arr(str_arr: &StringTArray, _arr_size: usize, space_chars: &str) -> StringT {
    let space_bytes = space_chars.as_bytes();
    let mut str_size = if str_arr.len() > 1 { space_bytes.len() * (str_arr.len() - 1) } else { 0 };
    for s in str_arr {
        str_size += s.size;
    }

    let mut join_bytes = Vec::with_capacity(str_size);
    for (i, s) in str_arr.iter().enumerate() {
        join_bytes.extend_from_slice(&s.bytes);
        if i != str_arr.len() - 1 {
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

This translation maintains the behavior and structure of the original C code while adhering to safe Rust practices, ensuring automatic memory management and avoiding the use of `unsafe` blocks.