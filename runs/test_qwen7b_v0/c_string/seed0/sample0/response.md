### FILE: src/string_t.rs
```rust
// Import necessary modules
use std::mem::replace;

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

// Helper function to check if a character is a whitespace
fn is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.as_bytes().contains(&byte)
}

// Function Implementations
impl StringT {
    /// Allocate new string by given size.
    pub fn new_string(size: usize) -> Self {
        Self {
            bytes: vec![0; size],
            size,
        }
    }

    /// Allocate new string by given bytes.
    pub fn new_string_from_bytes(bytes: &str) -> Self {
        let bytes_vec: Vec<u8> = bytes.bytes().collect();
        Self {
            bytes: bytes_vec,
            size: bytes_vec.len(),
        }
    }

    /// Free string's allocated memory. This does nothing in Rust since Vec handles memory automatically.
    pub fn string_free(self) {}

    /// Return string length.
    pub fn string_len(&self) -> usize {
        self.size
    }

    /// Return string bytes as a slice.
    pub fn string_bytes(&self) -> &[u8] {
        &self.bytes[..self.size]
    }

    /// Return true if strings are equal.
    pub fn string_eq(&self, other: &Self) -> BoolT {
        self.bytes == other.bytes
    }

    /// Return copy of the string.
    pub fn string_copy(&self) -> Self {
        Self {
            bytes: self.bytes.clone(),
            size: self.size,
        }
    }

    /// Return result of 2 strings concatenation.
    pub fn string_concat(first: &Self, second: &Self) -> Self {
        let mut bytes = first.bytes.clone();
        bytes.extend(second.bytes.iter().take(second.size));
        Self {
            bytes,
            size: bytes.len(),
        }
    }

    /// Return string's sub string.
    pub fn string_substr(&self, pos: usize, len: usize) -> Self {
        let end = pos + len;
        if end > self.size {
            panic!("Substring out of bounds");
        }
        Self {
            bytes: self.bytes[pos..end].to_vec(),
            size: len,
        }
    }

    /// Return true if string starts with given prefix.
    pub fn string_startswith(&self, prefix: &str) -> BoolT {
        let prefix_bytes: Vec<u8> = prefix.bytes().collect();
        if prefix_bytes.len() > self.size {
            return false;
        }
        self.bytes.starts_with(&prefix_bytes)
    }

    /// Return true if string ends with given suffix.
    pub fn string_endswith(&self, suffix: &str) -> BoolT {
        let suffix_bytes: Vec<u8> = suffix.bytes().collect();
        if suffix_bytes.len() > self.size {
            return false;
        }
        self.bytes.ends_with(&suffix_bytes)
    }

    /// Returns the index of substring's occurrence in string. Otherwise returns None.
    pub fn string_find(&self, chars: &str) -> Option<usize> {
        let chars_bytes: Vec<u8> = chars.bytes().collect();
        if chars_bytes.is_empty() {
            return Some(0);
        }
        self.bytes.windows(chars_bytes.len()).position(|window| window == chars_bytes)
    }

    /// Return string without STRING_T_SPACE_CHARS_ARR at the start and end.
    pub fn string_strip(&self) -> Self {
        let start_pos = self.bytes.iter().position(|&b| !is_space_char(b)).unwrap_or(self.size);
        let end_pos = self.bytes.iter().rposition(|&b| !is_space_char(b)).unwrap_or(0);
        self.string_substr(start_pos, end_pos - start_pos + 1)
    }

    /// Split string by STRING_T_SPACE_CHARS_ARR symbols and return strings array.
    pub fn string_split(&self, arr_size: &mut usize) -> StringTArray {
        self.split_helper(STRING_T_SPACE_CHARS_ARR.as_bytes(), arr_size)
    }

    /// Split string by given chars and return strings array.
    pub fn string_split_by(&self, arr_size: &mut usize, split_chars: &str) -> StringTArray {
        self.split_helper(split_chars.as_bytes(), arr_size)
    }

    /// Helper function to split string by a set of characters
    fn split_helper(&self, split_chars: &[u8], arr_size: &mut usize) -> StringTArray {
        let mut str_count = 0;
        let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];

        if self.size == 0 {
            str_count = 1;
            let mut str_arr = Vec::with_capacity(str_count);
            str_arr.push(self.string_copy());
            *arr_size = str_count;
            return str_arr;
        }

        let mut start_pos = 0;
        for pos in 0..self.size {
            if split_chars.contains(&self.bytes[pos]) {
                indexes[str_count * 2] = start_pos;
                indexes[str_count * 2 + 1] = pos;
                start_pos = pos + 1;
                str_count += 1;
            }
        }
        if start_pos < self.size {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = self.size;
            str_count += 1;
        }

        let mut str_arr = Vec::with_capacity(str_count);
        for idx in 0..str_count {
            let sub_str_start_pos = indexes[idx * 2];
            let sub_str_end_pos = indexes[idx * 2 + 1];
            str_arr.push(self.string_substr(sub_str_start_pos, sub_str_end_pos - sub_str_start_pos));
        }
        *arr_size = str_count;
        str_arr
    }

    /// Join given strings array with separator chars into one string.
    pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> Self {
        let mut total_size = 0;
        for str_item in str_arr.iter().take(arr_size) {
            total_size += str_item.size;
        }
        total_size += space_chars.len() * (arr_size - 1);

        let mut result = Self::new_string(total_size);
        let mut offset = 0;
        for str_item in str_arr.iter().take(arr_size) {
            result.bytes[offset..offset + str_item.size].copy_from_slice(&str_item.bytes[..str_item.size]);
            offset += str_item.size;
            if offset < result.size {
                result.bytes[offset..offset + space_chars.len()].copy_from_slice(space_chars.as_bytes());
                offset += space_chars.len();
            }
        }
        result
    }
}
```

This translation maintains the functionality of the original C code while adhering to Rust's safety and idiomatic patterns. The `StringT` struct uses `Vec<u8>` to manage the string data, which handles memory allocation and deallocation automatically. The helper function `is_space_char` checks if a character is a whitespace, and it's used within various string operations. The `string_split` and `string_split_by` methods handle splitting the string based on specified characters, and `string_join_arr` joins multiple strings with a given separator.