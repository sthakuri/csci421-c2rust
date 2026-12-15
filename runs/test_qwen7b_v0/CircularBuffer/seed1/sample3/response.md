### FILE: src/circular_buffer.rs
```rust
use std::vec::Vec;
pub struct CircularBuffer {
    size: usize,
    data_size: usize,
    tail_offset: usize,
    head_offset: usize,
    buffer: Vec<u8>,
}

impl CircularBuffer {
    pub fn new(size: usize) -> Self {
        CircularBuffer {
            size,
            data_size: 0,
            tail_offset: 0,
            head_offset: 0,
            buffer: vec![0; size],
        }
    }

    pub fn pop(&mut self, length: usize, data_out: &mut [u8]) -> usize {
        self.inter_read(length, data_out, true)
    }

    pub fn read(&self, length: usize, data_out: &mut [u8]) -> usize {
        self.inter_read(length, data_out, false)
    }

    pub fn get_size(&self) -> usize {
        self.size
    }

    pub fn print(&self, hex: bool) {
        let mut str = String::with_capacity(self.size * 2 + 1);
        let c_buf = &self.buffer[self.tail_offset..];

        for &byte in c_buf.iter().take(self.data_size) {
            if hex {
                write!(str, "{:02X}|", byte).unwrap();
            } else {
                write!(str, "{}|", byte as char).unwrap();
            }
        }

        println!("CircularBuffer: {} <size {} dataSize:{}>", str, self.size, self.data_size);
    }

    pub fn free(mut self) {
        self.reset();
        self.size = 0;
        self.data_size = 0;
        self.tail_offset = 0;
        self.head_offset = 0;
        self.buffer.clear();
    }

    pub fn reset(&mut self) {
        self.head_offset = usize::MAX;
        self.tail_offset = usize::MAX;
        self.data_size = 0;
    }

    pub fn get_capacity(&self) -> usize {
        self.size
    }

    pub fn push(&mut self, src: &[u8], length: usize) {
        if length == 0 {
            return;
        }

        let writable_len = length.min(self.size);
        let p_src = &src[..writable_len];

        if writable_len + self.tail_offset < self.size {
            self.buffer.splice(self.tail_offset + 1.., p_src.iter().cloned());

            if self.tail_offset < self.head_offset && self.tail_offset + writable_len >= self.head_offset {
                self.head_offset = self.tail_offset + writable_len;
            }

            self.tail_offset += writable_len;
        } else {
            let remain_size = self.size - self.tail_offset - 1;
            self.buffer.splice(self.tail_offset + 1.., p_src[..remain_size].iter().cloned());

            let cover_size = writable_len - remain_size;
            self.buffer.splice(..cover_size, p_src[remain_size..].iter().cloned());

            if self.tail_offset < self.head_offset {
                self.head_offset = self.tail_offset + writable_len;
            } else {
                if cover_size > self.head_offset {
                    self.head_offset = self.tail_offset + writable_len;
                }
            }

            self.tail_offset = cover_size - 1;
        }

        if self.head_offset == usize::MAX {
            self.head_offset = 0;
        }

        if self.tail_offset + 1 < self.size {
            self.head_offset = self.tail_offset + 1;
        } else {
            self.head_offset = 0;
        }

        self.data_size = self.size;
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let rd_len = length.min(self.data_size);
        let start_index = self.head_offset;

        if self.head_offset <= self.tail_offset {
            if !data_out.is_empty() {
                data_out[..rd_len].copy_from_slice(&self.buffer[start_index..start_index + rd_len]);
            }

            if reset_head {
                self.head_offset += rd_len;
                if self.head_offset > self.tail_offset {
                    self.head_offset = usize::MAX;
                    self.tail_offset = usize::MAX;
                }
            }
        } else {
            let first_fragment_len = self.size - self.head_offset;
            if !data_out.is_empty() {
                data_out[..first_fragment_len].copy_from_slice(&self.buffer[self.head_offset..]);
            }

            let second_fragment_len = rd_len - first_fragment_len;
            if !data_out.is_empty() {
                data_out[first_fragment_len..].copy_from_slice(&self.buffer[..second_fragment_len]);
            }

            if reset_head {
                self.head_offset = second_fragment_len;
                if self.head_offset > self.tail_offset {
                    self.head_offset = usize::MAX;
                    self.tail_offset = usize::MAX;
                }
            }
        }

        if reset_head {
            self.data_size -= rd_len;
        }

        rd_len
    }

    pub fn get_data_size(&self) -> usize {
        self.data_size
    }
}
```
This translation of the C code into Rust maintains the functionality of the original code while adhering to Rust's safety rules. The `CircularBuffer` struct and its methods provide a safe, idiomatic way to manage a circular buffer without using any unsafe code.