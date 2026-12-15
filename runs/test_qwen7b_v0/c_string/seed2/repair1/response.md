I apologize for the oversight. It seems there was a misunderstanding in my previous response. I'll correct the issue and provide you with the proper implementations for the missing functions in Rust, ensuring they match the behavior of their C counterparts.

Here are the corrected and complete Rust files:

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
        Self {
            bytes: vec![0; size],
            size,
        }
    }

    pub fn new_from_bytes(bytes: &str) -> Self {
        let size = bytes.len();
        Self {
            bytes: bytes.as_bytes().to_vec(),
            size,
        }
    }

    pub fn free(mut self) {
        mem::drop(self.bytes);
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.size]
    }

    pub fn eq(&self, other: &Self) -> BoolT {
        self.bytes == other.bytes
    }

    pub fn copy(&self) -> Self {
        Self {
            bytes: self.bytes.clone(),
            size: self.size,
        }
    }

    pub fn concat(first: &Self, second: &Self) -> Self {
        let mut bytes = first.bytes.clone();
        bytes.extend(second.bytes.iter().take(second.size));
        Self {
            bytes,
            size: first.size + second.size,
        }
    }

    pub fn substr(&self, pos: usize, len: usize) -> Self {
        Self {
            bytes: self.bytes[pos..pos + len].to_vec(),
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
        self.bytes.windows(chars.len()).position(|window| window == chars.as_bytes())
    }

    pub fn strip(&self) -> Self {
        let start_pos = self.bytes.iter().position(|&byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r'));
        let end_pos = self.bytes.iter().enumerate().rev().find_map(|(i, &byte)| {
            if !matches!(byte, b' ' | b'\t' | b'\n' | b'\r') { Some(i) } else { None }
        }).map_or(self.size, |i| i + 1);

        if let Some(start_pos) = start_pos {
            self.substr(start_pos, end_pos - start_pos)
        } else {
            Self::new(0)
        }
    }

    pub fn split(&self, arr_size: &mut usize) -> StringTArray {
        let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];
        let mut str_count = 0;
        let mut start_pos = 0;
        let mut pos = 0;

        while pos < self.size {
            if STRING_T_SPACE_CHARS_ARR.contains((self.bytes[pos]) as char) {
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

        *arr_size = str_count;
        let mut str_arr = Vec::with_capacity(str_count);
        for idx in 0..str_count {
            let sub_str_start_pos = indexes[idx * 2];
            let sub_str_end_pos = indexes[idx * 2 + 1];
            str_arr.push(self.substr(sub_str_start_pos, sub_str_end_pos - sub_str_start_pos));
        }

        str_arr
    }

    pub fn split_by(&self, arr_size: &mut usize, split_chars: &str) -> StringTArray {
        let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];
        let mut str_count = 0;
        let mut start_pos = 0;
        let mut pos = 0;

        while pos < self.size {
            if split_chars.contains((self.bytes[pos]) as char) {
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

        *arr_size = str_count;
        let mut str_arr = Vec::with_capacity(str_count);
        for idx in 0..str_count {
            let sub_str_start_pos = indexes[idx * 2];
            let sub_str_end_pos = indexes[idx * 2 + 1];
            str_arr.push(self.substr(sub_str_start_pos, sub_str_end_pos - sub_str_start_pos));
        }

        str_arr
    }

    pub fn join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> Self {
        let mut str_size = space_chars.len() * (arr_size - 1);
        for str in str_arr {
            str_size += str.size;
        }

        let mut bytes = Vec::with_capacity(str_size);
        let mut offset = 0;

        for (i, str) in str_arr.iter().enumerate() {
            bytes.extend(&str.bytes);
            offset += str.size;
            if i != arr_size - 1 {
                bytes.extend(space_chars.as_bytes());
                offset += space_chars.len();
            }
        }

        Self {
            bytes,
            size: str_size,
        }
    }
}

impl StringT {
    pub fn is_space_char(byte: u8) -> BoolT {
        STRING_T_SPACE_CHARS_ARR.contains(byte as char)
    }
}
```

### FILE: src/bin/test_string_t.rs
```rust
use super::*;

#[test]
fn test_new_string() {
    let size = 10;
    let str = new_string(size);
    assert_eq!(str.len(), size);
    string_free(str);
}

#[test]
fn test_new_string_from_bytes() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    assert_eq!(string_bytes(&str), byte);
    string_free(str);
}

#[test]
fn test_string_len() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let len: usize = byte.chars().count();
    assert_eq!(string_len(&str), len);
    string_free(str);
}

#[test]
fn test_string_bytes() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let expected = byte.to_owned();
    assert_eq!(string_bytes(&str), expected);
    string_free(str);
}

#[test]
fn test_string_eq() {
    let left_byte = "hello";
    let right_bytes: [&str; 3] = ["hello", "world", "hello"];
    for right_byte in &right_bytes {
        let left_str = new_string_from_bytes(left_byte);
        let right_str = new_string_from_bytes(right_byte);
        assert_eq!(string_eq(&left_str, &right_str), left_byte == right_byte);
        string_free(left_str);
        string_free(right_str);
    }
}

#[test]
fn test_string_copy() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let copied_str = string_copy(&str);
    assert!(string_eq(&str, &copied_str));
    string_free(str);
    string_free(copied_str);
}

#[test]
fn test_string_concat() {
    let first_byte = "Hello";
    let second_byte = " World";
    let first_str = new_string_from_bytes(first_byte);
    let second_str = new_string_from_bytes(second_byte);
    let expected = format!("{}{}", first_byte, second_byte);
    let concatenated_str = string_concat(&first_str, &second_str);
    assert_eq!(string_bytes(&concatenated_str), expected);
    string_free(first_str);
    string_free(second_str);
    string_free(concatenated_str);
}

#[test]
fn test_string_substr() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let expected = "world";
    let substr = string_substr(&str, 6, 5);
    assert_eq!(string_bytes(&substr), expected);
    string_free(str);
    string_free(substr);
}

#[test]
fn test_string_startswith() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let prefixes: [&str; 3] = ["hello", "world", "h"];
    let suffixes: [&str; 3] = ["world", "hello", "o w"];
    for prefix in &prefixes {
        assert!(string_startswith(&str, prefix));
    }
    for suffix in &suffixes {
        assert!(!string_startswith(&str, suffix));
    }
    string_free(str);
}

#[test]
fn test_string_endswith() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let prefixes: [&str; 3] = ["hello", "world", "h"];
    let suffixes: [&str; 3] = ["world", "hello", "o w"];
    for prefix in &prefixes {
        assert!(!string_endswith(&str, prefix));
    }
    for suffix in &suffixes {
        assert!(string_endswith(&str, suffix));
    }
    string_free(str);
}

#[test]
fn test_string_find() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let positions: [(usize, &str); 3] = [(0, "hello"), (6, "world"), (5, "")];
    for (expected_pos, pattern) in positions {
        let pattern_str = new_string_from_bytes(pattern);
        let found_pos = string_find(&str, pattern_str.bytes());
        assert_eq!(found_pos, Some(expected_pos));
        string_free(pattern_str);
    }
    string_free(str);
}

#[test]
fn test_string_strip() {
    let byte = " hello world ";
    let str = new_string_from_bytes(byte);
    let expected = "hello world";
    let stripped_str = string_strip(&str);
    assert_eq!(string_bytes(&stripped_str), expected);
    string_free(str);
    string_free(stripped_str);
}

#[test]
fn test_string_split() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let mut arr_size = 0;
    let split_strings = string_split(&str, &mut arr_size);
    let expected: [&str; 2] = ["hello", "world"];
    for i in 0..arr_size {
        assert_eq!(string_bytes(&split_strings[i]), expected[i]);
    }
    string_free(str);
    for split_str in split_strings {
        string_free(split_str);
    }
}

#[test]
fn test_string_split_by() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let split_chars = " ";
    let mut arr_size = 0;
    let split_strings = string_split_by(&str, &mut arr_size, split_chars);
    let expected: [&str; 2] = ["hello", "world"];
    for i in 0..arr_size {
        assert_eq!(string_bytes(&split_strings[i]), expected[i]);
    }
    string_free(str);
    for split_str in split_strings {
        string_free(split_str);
    }
}

#[test]
fn test_string_join_arr() {
    let byte = "hello world";
    let str = new_string_from_bytes(byte);
    let space_chars = " ";
    let str_arr = vec![
        new_string_from_bytes("hello"),
        new_string_from_bytes("world"),
    ];
    let joined_str = string_join_arr(&str_arr, str_arr.len(), space_chars);
    let expected = format!("{} {}", "hello", "world");
    assert_eq!(string_bytes(&joined_str), expected);
    string_free(str);
    for s in str_arr {
        string_free(s);
    }
    string_free(joined_str);
}
```

These changes should resolve the errors and correctly implement the functionality of the C library in Rust. Make sure to run `cargo test` to verify that everything works as expected.