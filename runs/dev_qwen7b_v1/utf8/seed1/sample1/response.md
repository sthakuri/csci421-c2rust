### FILE: src/utf8.rs

```rust
// Import necessary modules
use std::convert::TryFrom;

// Struct Definitions
#[derive(Debug, Clone)]
pub struct Utf8Validity {
    pub valid: bool,
    pub valid_upto: usize,
}

#[derive(Debug, Clone)]
pub struct OwnedUtf8String {
    pub str: String,
    pub byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8Char {
    pub str: String,
    pub byte_len: u8,
}

#[derive(Debug, Clone)]
pub struct Utf8CharValidity {
    pub valid: bool,
    pub next_offset: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8String {
    pub str: String,
    pub byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct Utf8CharIter {
    pub str: String,
    pub offset: usize,
}

// Helper function to get the byte length of a UTF-8 character
fn get_utf8_char_byte_length(byte: u8) -> u8 {
    if byte & 0b10000000 == 0 {
        1
    } else if byte & 0b11100000 == 0b11000000 {
        2
    } else if byte & 0b11110000 == 0b11100000 {
        3
    } else if byte & 0b11111000 == 0b11110000 {
        4
    } else {
        0
    }
}

// Helper function to check if a byte is a continuation byte
fn is_continuation_byte(byte: u8) -> bool {
    byte & 0b11000000 == 0b10000000
}

// Function Definitions
impl Utf8CharValidity {
    pub fn new(valid: bool, next_offset: usize) -> Self {
        Self { valid, next_offset }
    }
}

impl From<Utf8Char> for u32 {
    fn from(uchar: Utf8Char) -> Self {
        let mut result: u32 = 0;
        let bytes: Vec<u8> = uchar.str.as_bytes().to_vec();

        match bytes.len() {
            1 => result |= bytes[0] as u32 & 0b01111111,
            2 => result |= (bytes[0] as u32 & 0b00011111) << 6 | (bytes[1] as u32 & 0b00111111),
            3 => result |= (bytes[0] as u32 & 0b00001111) << 12 | (bytes[1] as u32 & 0b00111111) << 6 | (bytes[2] as u32 & 0b00111111),
            4 => result |= (bytes[0] as u32 & 0b00000111) << 18 | (bytes[1] as u32 & 0b00111111) << 12 | (bytes[2] as u32 & 0b00111111) << 6 | (bytes[3] as u32 & 0b00111111),
            _ => {}
        }

        result
    }
}

impl OwnedUtf8String {
    pub fn new(str: String, byte_len: usize) -> Self {
        Self { str, byte_len }
    }
}

impl Utf8String {
    pub fn new(str: String, byte_len: usize) -> Self {
        Self { str, byte_len }
    }
}

impl Utf8CharIter {
    pub fn new(str: String) -> Self {
        Self { str, offset: 0 }
    }
}

impl OwnedUtf8String {
    pub fn free(self) {
        drop(self);
    }
}

impl Utf8Char {
    pub fn new(str: String, byte_len: u8) -> Self {
        Self { str, byte_len }
    }
}

impl Utf8CharIter {
    pub fn next(&mut self) -> Option<Utf8Char> {
        if self.offset >= self.str.len() {
            return None;
        }

        let start = self.offset;
        let byte_length = get_utf8_char_byte_length(self.str.as_bytes()[self.offset]);

        if byte_length == 0 {
            self.offset += 1;
            return Some(Utf8Char::new(String::from("\0"), 1));
        }

        self.offset += byte_length as usize;
        Some(Utf8Char::new(self.str[start..self.offset].to_string(), byte_length))
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl Utf8Char {
    pub fn nth_char(ustr: &Utf8String, char_index: usize) -> Option<Self> {
        let mut iter = Utf8CharIter::new(ustr.str.clone());
        let mut count = 0;

        while let Some(ch) = iter.next() {
            if count == char_index {
                return Some(ch);
            }
            count += 1;
        }

        None
    }
}

impl Utf8String {
    pub fn slice(&self, byte_index: usize, byte_len: usize) -> Self {
        if byte_index > self.byte_len {
            return Utf8String::new(String::new(), 0);
        }

        let end_index = byte_index.saturating_add(byte_len);
        if end_index > self.byte_len {
            end_index = self.byte_len;
        }

        let slice_str = self.str.get(byte_index..end_index).unwrap_or("");
        let mut new_str = slice_str.to_string();
        new_str.push('\0');
        Utf8String::new(new_str, end_index)
    }

    pub fn count_chars(&self) -> usize {
        let mut count = 0;
        let mut iter = Utf8CharIter::new(self.str.clone());

        while iter.next().is_some() {
            count += 1;
        }

        count
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
        self.byte_len = 0;
    }
}

impl OwnedUtf8String {
    pub fn as_utf8_string(&self) -> Utf8String {
        Utf8String::new(self.str.clone(), self.byte_len)
    }
}

impl OwnedUtf8String {
    pub fn make_from_c_str(c_str: &[u8]) -> Result<Self, &'static str> {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8(c_str: &[u8]) -> Result<Self, &'static str> {
        if !validate_utf8(c_str) {
            return Err("Invalid UTF-8 string");
        }

        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        Ok(Self::new(utf8_str, c_str.len()))
    }
}

impl OwnedUtf8String {
    pub fn make_from_utf8_lossy(c_str: &[u8]) -> Self {
        let utf8_str = String::from_utf8_lossy(c_str).into_owned();
        let byte_len = utf8_str.chars().map(|c| c.len_utf8()).sum();
        Self::new(utf8_str, byte_len)
    }
}

impl OwnedUtf8String {
    pub fn free(&mut self) {
        self.str.clear();
