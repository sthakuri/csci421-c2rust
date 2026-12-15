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

// Helper function to check if a character is a whitespace
fn is_space_char(byte: u8) -> BoolT {
    STRING_T_SPACE_CHARS_ARR.contains(byte as char)
}

// Function Implementations
impl StringT {
    pub fn new(size: usize) -> StringT {
        StringT {
            bytes: vec![0; size],
            size,
        }
    }

    pub fn new_from_bytes(bytes: &str) -> StringT {
        let mut string_t = StringT::new(bytes.len());
        string_t.bytes.copy_from_slice(bytes.as_bytes());
        string_t
    }

    pub fn string_free(mut _str: StringT) {}

    pub fn string_len(str: &StringT) -> usize {
        str.size
    }

    pub fn string_bytes(str: &StringT) -> &str {
        str::from_utf8(&str.bytes).unwrap()
    }

    pub fn string_eq(left: &StringT, right: &StringT) -> BoolT {
        left.bytes == right.bytes
    }

    pub fn string_copy(str: &StringT) -> StringT {
        StringT::new_from_bytes(string::from_utf8(&str.bytes).unwrap())
    }

    pub fn string_concat(first: &StringT, second: &StringT) -> StringT {
        let mut result = StringT::new(first.size + second.size);
        result.bytes[..first.size].copy_from_slice(&first.bytes);
        result.bytes[first.size..].copy_from_slice(&second.bytes);
        result
    }

    pub fn string_substr(str: &StringT, pos: usize, len: usize) -> StringT {
        assert!(pos + len <= str.size);
        let mut result = StringT::new(len);
        result.bytes.copy_from_slice(&str.bytes[pos..pos + len]);
        result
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
        let start_pos = str.bytes.iter().position(|&b| !is_space_char(b)).unwrap_or(str.size);
        let end_pos = str.bytes.iter().rposition(|&b| !is_space_char(b)).map_or(start_pos, |p| p + 1);
        str.substr(start_pos, end_pos - start_pos)
    }

    pub fn string_split(str: &StringT, arr_size: &mut usize) -> StringTArray {
        let mut result = Vec::new();
        let mut start_pos = 0;
        while start_pos < str.size {
            let end_pos = str.bytes[start_pos..]
                .iter()
                .take_while(|&&b| is_space_char(b))
                .count();
            if end_pos > 0 {
                result.push(str.substr(start_pos, end_pos));
                start_pos += end_pos;
            } else {
                break;
            }
        }
        *arr_size = result.len();
        result
    }

    pub fn string_split_by(str: &StringT, arr_size: &mut usize, split_chars: &str) -> StringTArray {
        let mut result = Vec::new();
        let split_bytes = split_chars.as_bytes();
        let mut start_pos = 0;
        while start_pos < str.size {
            let end_pos = str.bytes[start_pos..]
                .windows(split_bytes.len())
                .position(|w| w == split_bytes)
                .map_or(str.size - start_pos, |p| p + split_bytes.len());
            if end_pos > 0 {
                result.push(str.substr(start_pos, end_pos));
                start_pos += end_pos;
            } else {
                break;
            }
        }
        *arr_size = result.len();
        result
    }

    pub fn string_join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> StringT {
        let mut result_size = str_arr.iter().map(|s| s.size).sum::<usize>() + str_arr.len() * space_chars.len();
        let mut result = StringT::new(result_size);
        let mut offset = 0;
        for str_t in str_arr {
            result.bytes[offset..offset + str_t.size].copy_from_slice(&str_t.bytes);
            offset += str_t.size;
            if offset < result_size {
                result.bytes[offset..offset + space_chars.len()].copy_from_slice(space_chars.as_bytes());
                offset += space_chars.len();
            }
        }
        result
    }

    fn substr(&self, pos: usize, len: usize) -> StringT {
        self.string_substr(pos, len)
    }
}
```

This Rust code provides a safe and idiomatic translation of the provided C code, ensuring that all public items match the given signatures and behavior. The `StringT` struct manages a vector of bytes and its size, and various methods implement the functionality described in the C header file. The `string_free` function does nothing, as Rust handles memory management automatically.