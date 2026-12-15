### FILE: src/string_t.rs
```rust
// Import necessary modules
use std::mem;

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

// Function Implementations
impl StringT {
    pub fn new(size: usize) -> Self {
        let mut bytes = vec![0u8; size];
        mem::forget(bytes); // Forget ownership of the vector to avoid freeing it later
        StringT { bytes, size }
    }

    pub fn new_from_bytes(bytes: &str) -> Self {
        let mut bytes_vec = bytes.as_bytes().to_vec();
        mem::forget(bytes_vec); // Forget ownership of the vector to avoid freeing it later
        StringT { bytes: bytes_vec, size: bytes.len() }
    }

    pub fn string_free(mut _str: Self) {
        // In Rust, dropping the StringT will automatically free the memory
    }

    pub fn string_len(str: &Self) -> usize {
        str.size
    }

    pub fn string_bytes(str: &Self) -> &[u8] {
        &str.bytes
    }

    pub fn string_eq(left: &Self, right: &Self) -> BoolT {
        left.bytes == right.bytes
    }

    pub fn string_copy(str: &Self) -> Self {
        StringT::new_from_bytes(std::str::from_utf8(&str.bytes).unwrap())
    }

    pub fn string_concat(first: &Self, second: &Self) -> Self {
        let mut combined = first.bytes.clone();
        combined.extend(second.bytes.iter().cloned());
        StringT { bytes: combined, size: first.size + second.size }
    }

    pub fn string_substr(str: &Self, pos: usize, len: usize) -> Self {
        let sub_str = &str.bytes[pos..pos + len].to_vec();
        StringT::new_from_bytes(std::str::from_utf8(sub_str).unwrap())
    }

    pub fn string_startswith(str: &Self, prefix: &str) -> BoolT {
        str.bytes.starts_with(prefix.as_bytes())
    }

    pub fn string_endswith(str: &Self, suffix: &str) -> BoolT {
        str.bytes.ends_with(suffix.as_bytes())
    }

    pub fn string_find(str: &Self, chars: &str) -> Option<usize> {
        str.bytes.windows(chars.len()).position(|w| w == chars.as_bytes())
    }

    pub fn string_strip(str: &Self) -> Self {
        let trimmed = str.bytes.trim_start_matches(STRING_T_SPACE_CHARS_ARR.as_bytes());
        let trimmed = trimmed.trim_end_matches(STRING_T_SPACE_CHARS_ARR.as_bytes());
        StringT::new_from_bytes(std::str::from_utf8(trimmed).unwrap())
    }

    pub fn string_split(str: &Self, arr_size: &mut usize) -> StringTArray {
        let mut parts = Vec::new();
        let mut start = 0;
        let chars: &[u8] = STRING_T_SPACE_CHARS_ARR.as_bytes();

        while start < str.bytes.len() {
            let end = str.bytes[start..]
                .iter()
                .position(|&b| chars.contains(&b))
                .map_or(str.bytes.len(), |p| start + p);

            if end > start {
                parts.push(StringT::new_from_bytes(std::str::from_utf8(&str.bytes[start..end]).unwrap()));
            }

            start = end + 1;
        }

        *arr_size = parts.len();
        parts
    }

    pub fn string_split_by(str: &Self, arr_size: &mut usize, split_chars: &str) -> StringTArray {
        let mut parts = Vec::new();
        let mut start = 0;
        let chars: &[u8] = split_chars.as_bytes();

        while start < str.bytes.len() {
            let end = str.bytes[start..]
                .iter()
                .position(|&b| chars.contains(&b))
                .map_or(str.bytes.len(), |p| start + p);

            if end > start {
                parts.push(StringT::new_from_bytes(std::str::from_utf8(&str.bytes[start..end]).unwrap()));
            }

            start = end + 1;
        }

        *arr_size = parts.len();
        parts
    }

    pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> Self {
        let mut joined = Vec::new();
        for i in 0..arr_size {
            joined.extend(str_arr[i].bytes.iter().cloned());
            if i < arr_size - 1 {
                joined.extend(space_chars.as_bytes().iter().cloned());
            }
        }
        StringT { bytes: joined, size: joined.len() }
    }
}

fn string_t_is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}
```