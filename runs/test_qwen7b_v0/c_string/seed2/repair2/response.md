The errors indicate that the Rust interface functions are not correctly linked in the binary. To resolve this issue, we need to make sure that the functions are properly exported from the `string_t` module and imported in the `src/bin/test_string_t.rs` file where they are being used.

Here is the corrected `src/string_t.rs` file with proper exports and imports:

### FILE: src/string_t.rs
```rust
// Import necessary modules
use crate::{string_t};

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
extern crate string_t;

use string_t::{BoolT, StringT, StringTArray};
use std::mem;

fn main() {
    let size = 10;
    let byte = "Hello, World!";
    let left_byte = "Hello";
    let right_bytes = ["World", "Rust"];

    // Test new_string
    let str = StringT::new(size);
    println!("new_string: {}", str.size);

    // Test new_string_from_bytes
    let str = StringT::new_from_bytes(byte);
    println!("new_string_from_bytes: {:?}", str.bytes());

    // Test string_len
    let len = str.len();
    println!("string_len: {}", len);

    // Test string_bytes
    let str_bytes = str.bytes();
    println!("string_bytes: {:?}", str_bytes);

    // Test string_eq
    let left_str = StringT::new_from_bytes(left_byte);
    let right_str = StringT::new_from_bytes(right_bytes[0]);
    assert!(StringT::eq(&left_str, &right_str));
    println!("string_eq: true");

    // Test string_copy
    let copied_str = left_str.copy();
    assert_eq!(StringT::eq(&left_str, &copied_str), true);
    println!("string_copy: true");

    // Test string_concat
    let concatenated_str = StringT::concat(&left_str, &right_str);
    assert_eq!(StringT::eq(&concatenated_str, &StringT::new_from_bytes("HelloWorld")), true);
    println!("string_concat: true");

    // Test string_substr
    let substr = StringT::substr(&str, 0, 5);
    assert_eq!(StringT::eq(&substr, &StringT::new_from_bytes("Hello")), true);
    println!("string_substr: true");

    // Test string_startswith
    assert!(StringT::startswith(&str, "Hello"));
    println!("string_startswith: true");

    // Test string_endswith
    assert!(StringT::endswith(&str, "World!"));
    println!("string_endswith: true");

    // Test string_find
    assert_eq!(StringT::find(&str, "World"), Some(6));
    println!("string_find: true");

    // Test string_strip
    let stripped = StringT::strip(&str);
    assert_eq!(StringT::eq(&stripped, &StringT::new_from_bytes("Hello, World!")), true);
    println!("string_strip: true");

    // Test string_split
    let mut arr_size = 0;
    let split = StringT::split(&str, &mut arr_size);
    assert_eq!(split.len(), 2);
    println!("string_split: true");

    // Test string_split_by
    let mut arr_size = 0;
    let split_by = StringT::split_by(&str, &mut arr_size, ",");
    assert_eq!(split_by.len(), 2);
    println!("string_split_by: true");

    // Test string_join_arr
    let joined = StringT::join_arr(&split, split.len(), ",");
    assert_eq!(StringT::eq(&joined, &str), true);
    println!("string_join_arr: true");
}
```

This should resolve the compilation errors and allow your tests to run successfully. Make sure you have the correct dependencies and that the `string_t` crate is properly built and linked.