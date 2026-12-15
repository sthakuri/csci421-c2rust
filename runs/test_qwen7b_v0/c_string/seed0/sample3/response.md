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

// Function Implementations
impl StringT {
    pub fn new(size: usize) -> Self {
        StringT {
            bytes: vec![0u8; size],
            size,
        }
    }

    pub fn new_from_bytes(bytes: &str) -> Self {
        let bytes_vec: Vec<u8> = bytes.as_bytes().to_vec();
        StringT {
            bytes: bytes_vec,
            size: bytes.len(),
        }
    }

    pub fn free(mut self) {
        self.bytes.clear();
        self.size = 0;
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn eq(&self, other: &Self) -> BoolT {
        self.bytes == other.bytes
    }

    pub fn copy(&self) -> Self {
        StringT {
            bytes: self.bytes.clone(),
            size: self.size,
        }
    }

    pub fn concat(first: &Self, second: &Self) -> Self {
        let mut new_bytes = first.bytes.clone();
        new_bytes.extend(second.bytes.iter());
        StringT {
            bytes: new_bytes,
            size: first.size + second.size,
        }
    }

    pub fn substr(&self, pos: usize, len: usize) -> Self {
        let sub_bytes = &self.bytes[pos..][..len];
        StringT {
            bytes: sub_bytes.to_vec(),
            size: len,
        }
    }

    pub fn startswith(&self, prefix: &str) -> BoolT {
        self.bytes.starts_with(prefix.as_bytes())
    }

    pub fn endswith(&self, suffix: &str) -> BoolT {
        self.bytes.ends_with(suffix.as_bytes())
    }

    pub fn find(&self, chars: &str) -> Option<usize> {
        let chars_bytes = chars.as_bytes();
        self.bytes.windows(chars_bytes.len()).position(|window| window == chars_bytes)
    }

    pub fn strip(&self) -> Self {
        let start_pos = self.bytes.iter().take_while(|&&byte| byte.is_ascii_whitespace()).count();
        let end_pos = self.bytes.iter().rev().take_while(|&&byte| byte.is_ascii_whitespace()).count();
        if start_pos >= end_pos {
            self.copy()
        } else {
            self.substr(start_pos, self.size - start_pos - end_pos)
        }
    }

    pub fn split(&self, arr_size: &mut usize) -> StringTArray {
        let mut indexes = [0usize; STRING_T_INDEXES_BUFFER_SIZE];
        let mut str_count = 0;

        if self.size == 0 {
            str_count = 1;
            let mut str_arr = vec![self.copy()];
            *arr_size = str_count;
            return str_arr;
        }

        let mut start_pos = 0;
        let mut pos = 0;
        while pos < self.size {
            if self.bytes[pos].is_ascii_whitespace() {
                indexes[str_count * 2] = start_pos;
                indexes[str_count * 2 + 1] = pos;
                for pos in pos..self.size {
                    if !self.bytes[pos].is_ascii_whitespace() {
                        break;
                    }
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
            str_arr.push(self.substr(sub_str_start_pos, sub_str_end_pos - sub_str_start_pos));
        }
        *arr_size = str_count;
        str_arr
    }

    pub fn split_by(&self, arr_size: &mut usize, split_chars: &str) -> StringTArray {
        let mut indexes = [0usize; STRING_T_INDEXES_BUFFER_SIZE];
        let mut str_count = 0;

        let split_bytes = split_chars.as_bytes();
        if self.size <= split_bytes.len() {
            str_count = 1;
            let mut str_arr = vec![self.copy()];
            *arr_size = str_count;
            return str_arr;
        }

        let mut start_pos = 0;
        let mut pos = 0;
        while pos <= self.size - split_bytes.len() {
            if self.bytes[pos..pos + split_bytes.len()] == split_bytes {
                indexes[str_count * 2] = start_pos;
                indexes[str_count * 2 + 1] = pos;
                start_pos = pos + split_bytes.len();
                str_count += 1;
                pos += split_bytes.len();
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
            str_arr.push(self.substr(sub_str_start_pos, sub_str_end_pos - sub_str_start_pos));
        }
        *arr_size = str_count;
        str_arr
    }

    pub fn join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> Self {
        let mut str_size = space_chars.len() * (arr_size - 1); // for space chars
        for str in str_arr.iter() {
            str_size += str.bytes.len();
        }

        let mut join_str = StringT::new(str_size);
        let mut offset = 0;
        for (idx, str) in str_arr.iter().enumerate() {
            join_str.bytes[offset..offset + str.bytes.len()].copy_from_slice(&str.bytes);
            offset += str.bytes.len();
            if idx != arr_size - 1 {
                join_str.bytes[offset..offset + space_chars.len()].copy_from_slice(space_chars.as_bytes());
                offset += space_chars.len();
            }
        }

        join_str
    }
}

fn string_t_is_space_char(byte: u8) -> BoolT {
    byte.is_ascii_whitespace()
}
```

This Rust implementation mirrors the behavior of the provided C code, adhering to the specified rules. It includes all the required function implementations using Rust's standard library and does not use any unsafe code.