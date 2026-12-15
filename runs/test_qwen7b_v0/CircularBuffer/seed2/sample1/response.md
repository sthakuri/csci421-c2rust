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
        let b = &self.buffer;
        let c_size = self.get_capacity();
        let mut str_buffer = String::with_capacity(2 * c_size + 1);

        for i in 0..c_size {
            let c = if self.data_size == 0 {
                '_'
            } else if self.tail_offset < self.head_offset {
                if i > self.tail_offset && i < self.head_offset {
                    '_'
                } else {
                    b[i] as char
                }
            } else {
                if i > self.tail_offset || i < self.head_offset {
                    '_'
                } else {
                    b[i] as char
                }
            };
            if hex {
                write!(str_buffer, "{:02X}|", c as u8).unwrap();
            } else {
                write!(str_buffer, "{}|", c).unwrap();
            }
        }

        println!("CircularBuffer: {} <size {} dataSize:{}>", str_buffer, self.get_capacity(), self.get_data_size());
    }

    pub fn free(self) {}

    pub fn reset(&mut self) {
        self.head_offset = 0;
        self.tail_offset = 0;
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

        let reset_head = if self.tail_offset + writable_len < self.size {
            self.tail_offset += writable_len;
            false
        } else {
            let remain_size = self.size - self.tail_offset - 1;
            self.tail_offset = 0;
            self.head_offset = 0;
            self.data_size = self.size;
            self.buffer[self.tail_offset..self.tail_offset + remain_size].copy_from_slice(&p_src[remain_size..]);
            self.buffer.copy_from_slice(&p_src[..remain_size]);
            true
        };

        if self.head_offset == 0 {
            self.head_offset = 1;
        }

        if reset_head {
            self.head_offset = self.tail_offset + 1;
        } else {
            if self.tail_offset >= self.head_offset {
                self.data_size = self.tail_offset - self.head_offset + 1;
            } else {
                self.data_size = self.size - (self.head_offset - self.tail_offset - 1);
            }
        }
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let mut rd_len = length.min(self.data_size);

        let start_index = self.head_offset;
        if self.head_offset <= self.tail_offset {
            if !data_out.is_empty() {
                data_out[..rd_len].copy_from_slice(&self.buffer[start_index..start_index + rd_len]);
            }
        } else {
            let frg1_len = self.size - self.head_offset;
            if !data_out.is_empty() {
                data_out[..frg1_len].copy_from_slice(&self.buffer[start_index..start_index + frg1_len]);
            }
            let frg2_len = rd_len - frg1_len;
            if !data_out.is_empty() {
                data_out[frg1_len..frg1_len + frg2_len].copy_from_slice(&self.buffer[..frg2_len]);
            }
        }

        if reset_head {
            self.head_offset += rd_len;
            if self.head_offset >= self.size {
                self.head_offset = 0;
            }
            self.data_size -= rd_len;
        }

        rd_len
    }

    pub fn get_data_size(&self) -> usize {
        self.data_size
    }
}
```