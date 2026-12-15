### FILE: src/string_t.rs
```rust
// Import necessary modules
use std::ffi::CStr;
use std::os::raw::c_char;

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

// Helper function to convert &str to StringT
fn cstr_to_stringt(cstr: &CStr) -> StringT {
    StringT {
        bytes: cstr.to_bytes().to_vec(),
        size: cstr.to_bytes().len(),
    }
}

// Helper function to convert StringT to CString
fn stringt_to_cstr(stringt: &StringT) -> Result<CStr, std::ffi::NulError> {
    CStr::from_bytes_with_nul(&[stringt.bytes.as_slice(), &[0]].concat())
}

// Function Implementations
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

pub fn string_free(_str: StringT) {}

pub fn string_len(str: &StringT) -> usize {
    str.size
}

pub fn string_bytes(str: &StringT) -> &str {
    unsafe { std::str::from_utf8_unchecked(&str.bytes) }
}

pub fn string_eq(left: &StringT, right: &StringT) -> BoolT {
    left.bytes == right.bytes
}

pub fn string_copy(str: &StringT) -> StringT {
    StringT {
        bytes: str.bytes.clone(),
        size: str.size,
    }
}

pub fn string_concat(first: &StringT, second: &StringT) -> StringT {
    let mut new_bytes = first.bytes.clone();
    new_bytes.extend(second.bytes.iter());
    StringT {
        bytes: new_bytes,
        size: new_bytes.len(),
    }
}

pub fn string_substr(str: &StringT, pos: usize, len: usize) -> StringT {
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
    str.bytes.windows(chars.len()).position(|w| w == chars.as_bytes())
}

pub fn string_strip(str: &StringT) -> StringT {
    let trimmed = str.bytes.trim_matches(|b| b.is_ascii_whitespace());
    StringT {
        bytes: trimmed.to_vec(),
        size: trimmed.len(),
    }
}

pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE * 2];
    let mut str_count = 0;
    let space_chars = STRING_T_SPACE_CHARS_ARR.as_bytes();

    if str.size == 0 {
        str_count = 1;
        let mut str_arr = vec![StringT::default(); str_count];
        str_arr[0] = str.clone();
        *arr_size = str_count;
        return str_arr;
    }

    let mut start_pos = 0;
    let mut pos = 0;
    while pos < str.size {
        if space_chars.contains(&str.bytes[pos]) {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;
            start_pos = pos + 1;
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

    let mut str_arr = vec![StringT::default(); str_count];
    for idx in 0..str_count {
        let sub_str_start_pos = indexes[idx * 2];
        let sub_str_end_pos = indexes[idx * 2 + 1];
        str_arr[idx] = StringT {
            bytes: str.bytes[sub_str_start_pos..sub_str_end_pos].to_vec(),
            size: sub_str_end_pos - sub_str_start_pos,
        };
    }
    *arr_size = str_count;
    str_arr
}

pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
    let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE * 2];
    let mut str_count = 0;
    let split_chars_bytes = split_chars.as_bytes();

    if str.size <= split_chars_bytes.len() {
        str_count = 1;
        let mut str_arr = vec![StringT::default(); str_count];
        str_arr[0] = str.clone();
        *arr_size = str_count;
        return str_arr;
    }

    let mut start_pos = 0;
    let mut pos = 0;
    while pos < str.size - split_chars_bytes.len() {
        if str.bytes[pos..pos + split_chars_bytes.len()] == split_chars_bytes {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = pos;
            start_pos = pos + split_chars_bytes.len();
            str_count += 1;
            pos += split_chars_bytes.len();
        } else {
            pos += 1;
        }
    }
    if pos != start_pos {
        indexes[str_count * 2] = start_pos;
        indexes[str_count * 2 + 1] = pos + 1;
        str_count += 1;
    }

    let mut str_arr = vec![StringT::default(); str_count];
    for idx in 0..str_count {
        let sub_str_start_pos = indexes[idx * 2];
        let sub_str_end_pos = indexes[idx * 2 + 1];
        str_arr[idx] = StringT {
            bytes: str.bytes[sub_str_start_pos..sub_str_end_pos].to_vec(),
            size: sub_str_end_pos - sub_str_start_pos,
        };
    }
    *arr_size = str_count;
    str_arr
}

pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> StringT {
    let mut str_size = space_chars.len() * (arr_size - 1);  // for space chars
    for strt in str_arr.iter() {
        str_size += strt.bytes.len();
    }

    let mut join_str = StringT {
        bytes: vec![0; str_size],
        size: str_size,
    };

    let mut offset = 0;
    for idx in 0..arr_size {
        let strt = &str_arr[idx];
        join_str.bytes[offset..offset + strt.bytes.len()].copy_from_slice(&strt.bytes);
        offset += strt.bytes.len();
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