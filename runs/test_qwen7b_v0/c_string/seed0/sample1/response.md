### FILE: src/string_t.rs
```rust
// Import necessary modules
use std::ffi::CStr;
use std::os::raw::c_char;
use std::ptr;
use std::slice;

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

// Helper function to convert &[u8] to &str safely
fn slice_to_cstr(slice: &[u8]) -> &CStr {
    unsafe { CStr::from_ptr(slice.as_ptr() as *const c_char) }
}

// Function Implementations
impl StringT {
    pub fn new(size: usize) -> Self {
        StringT {
            bytes: vec![0; size],
            size,
        }
    }

    pub fn new_from_bytes(bytes: &str) -> Self {
        let mut str_t = StringT::new(bytes.len());
        str_t.bytes.copy_from_slice(bytes.as_bytes());
        str_t.size = bytes.len();
        str_t
    }

    pub fn free(&self) {
        // In Rust, we don't need to manually free memory for heap allocations
        // This method is kept for compatibility with the C API
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn bytes(&self) -> &str {
        std::str::from_utf8(&self.bytes).unwrap_or("")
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

    pub fn concat(&self, other: &Self) -> Self {
        let mut new_str = StringT::new(self.size + other.size);
        new_str.bytes[..self.size].copy_from_slice(&self.bytes);
        new_str.bytes[self.size..].copy_from_slice(&other.bytes);
        new_str.size = self.size + other.size;
        new_str
    }

    pub fn substr(&self, pos: usize, len: usize) -> Self {
        let end = pos + len;
        assert!(end <= self.size, "Substring out of bounds");
        let mut sub_str = StringT::new(len);
        sub_str.bytes.copy_from_slice(&self.bytes[pos..end]);
        sub_str.size = len;
        sub_str
    }

    pub fn startswith(&self, prefix: &str) -> BoolT {
        self.bytes.starts_with(prefix.as_bytes())
    }

    pub fn endswith(&self, suffix: &str) -> BoolT {
        self.bytes.ends_with(suffix.as_bytes())
    }

    pub fn find(&self, chars: &str) -> Option<usize> {
        self.bytes.iter().position(|&b| chars.as_bytes().contains(&b))
    }

    pub fn strip(&self) -> Self {
        let start = self.bytes.iter().position(|&b| !STRING_T_SPACE_CHARS_ARR.contains(b as char)).unwrap_or(0);
        let end = self.bytes.iter().rposition(|&b| !STRING_T_SPACE_CHARS_ARR.contains(b as char)).unwrap_or_else(|| self.bytes.len() - 1);
        self.substr(start, end - start + 1)
    }

    pub fn split(&self, arr_size: &mut usize) -> StringTArray {
        let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];
        let mut str_count = 0;

        if self.bytes.is_empty() {
            str_count = 1;
            arr_size.write(str_count);
            return vec![self.copy()];
        }

        let mut start_pos = 0;
        for pos in 0..self.bytes.len() {
            if STRING_T_SPACE_CHARS_ARR.contains(self.bytes[pos] as char) {
                indexes[str_count * 2] = start_pos;
                indexes[str_count * 2 + 1] = pos;

                while pos < self.bytes.len() && STRING_T_SPACE_CHARS_ARR.contains(self.bytes[pos] as char) {
                    pos += 1;
                }

                start_pos = pos;
                str_count += 1;
            }
        }
        if start_pos < self.bytes.len() {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = self.bytes.len();
            str_count += 1;
        }

        arr_size.write(str_count);
        (0..str_count).map(|i| self.substr(indexes[i * 2], indexes[i * 2 + 1] - indexes[i * 2])).collect()
    }

    pub fn split_by(&self, arr_size: &mut usize, split_chars: &str) -> StringTArray {
        let mut indexes = [0; STRING_T_INDEXES_BUFFER_SIZE];
        let mut str_count = 0;

        if self.bytes.len() <= split_chars.len() {
            str_count = 1;
            arr_size.write(str_count);
            return vec![self.copy()];
        }

        let split_bytes: &[u8] = split_chars.as_bytes();
        let mut start_pos = 0;
        for pos in 0..=(self.bytes.len() - split_bytes.len()) {
            if &self.bytes[pos..pos + split_bytes.len()] == split_bytes {
                indexes[str_count * 2] = start_pos;
                indexes[str_count * 2 + 1] = pos;

                pos += split_bytes.len();

                start_pos = pos;
                str_count += 1;
            }
        }
        if start_pos < self.bytes.len() {
            indexes[str_count * 2] = start_pos;
            indexes[str_count * 2 + 1] = self.bytes.len();
            str_count += 1;
        }

        arr_size.write(str_count);
        (0..str_count).map(|i| self.substr(indexes[i * 2], indexes[i * 2 + 1] - indexes[i * 2])).collect()
    }

    pub fn join_arr(str_arr: &StringTArray, arr_size: usize, space_chars: &str) -> Self {
        let mut str_size = space_chars.len() * (arr_size - 1);
        for str_t in str_arr {
            str_size += str_t.size;
        }

        let mut join_str = StringT::new(str_size);
        let mut offset = 0;
        for (i, str_t) in str_arr.iter().enumerate() {
            join_str.bytes[offset..offset + str_t.size].copy_from_slice(&str_t.bytes);
            offset += str_t.size;
            if i != arr_size - 1 {
                join_str.bytes[offset..offset + space_chars.len()].copy_from_slice(space_chars.as_bytes());
                offset += space_chars.len();
            }
        }

        join_str
    }

    pub fn is_space_char(byte: u8) -> BoolT {
        STRING_T_SPACE_CHARS_ARR.contains(byte as char)
    }
}
```