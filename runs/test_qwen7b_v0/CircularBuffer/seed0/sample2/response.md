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
        let mut str = String::with_capacity(2 * self.size + 1);
        for i in 0..self.size {
            if self.data_size == 0 {
                str.push('_');
            } else if self.tail_offset < self.head_offset {
                if i > self.tail_offset && i < self.head_offset {
                    str.push('_');
                } else {
                    str.push(self.buffer[i] as char);
                }
            } else {
                if i > self.tail_offset || i < self.head_offset {
                    str.push('_');
                } else {
                    str.push(self.buffer[i] as char);
                }
            }
            if hex {
                str.push_str(&format!("{:02X}|", self.buffer[i]));
            } else {
                str.push('|');
            }
        }
        println!("CircularBuffer: {} <size {} dataSize:{}>", str, self.get_capacity(), self.get_data_size());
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
        self.head_offset = 0;
        self.tail_offset = 0;
        self.data_size = 0;
    }

    pub fn get_capacity(&self) -> usize {
        self.size
    }

    pub fn push(&mut self, src: &[u8], length: usize) {
        let writable_len = if length > self.size { self.size } else { length };
        let p_src = &src[..writable_len];

        if self.tail_offset + writable_len < self.size {
            self.buffer[self.tail_offset + 1..self.tail_offset + 1 + writable_len].copy_from_slice(p_src);
            self.tail_offset += writable_len;

            if self.tail_offset < self.head_offset && self.tail_offset + writable_len >= self.head_offset {
                self.head_offset = self.tail_offset + 1;
            }
        } else {
            let remain_size = self.size - self.tail_offset - 1;
            self.buffer[self.tail_offset + 1..self.tail_offset + 1 + remain_size].copy_from_slice(&p_src[..remain_size]);
            let cover_size = writable_len - remain_size;
            self.buffer[..cover_size].copy_from_slice(&p_src[remain_size..]);

            if self.tail_offset < self.head_offset {
                self.head_offset = self.tail_offset + 1;
            } else if cover_size > self.head_offset {
                self.head_offset = cover_size;
            }

            self.tail_offset = cover_size - 1;
        }

        if self.head_offset == 0 {
            self.head_offset = 1;
        }

        if self.tail_offset + 1 >= self.size {
            self.head_offset = 0;
        }

        self.data_size = if self.tail_offset >= self.head_offset {
            self.tail_offset - self.head_offset + 1
        } else {
            self.size - (self.head_offset - self.tail_offset - 1)
        };
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let rd_len = if length < self.data_size { length } else { self.data_size };

        if self.head_offset <= self.tail_offset {
            data_out[..rd_len].copy_from_slice(&self.buffer[self.head_offset..self.head_offset + rd_len]);
            if reset_head {
                self.head_offset += rd_len;
                if self.head_offset > self.tail_offset {
                    self.head_offset = 0;
                    self.tail_offset = 0;
                }
            }
        } else {
            let frg1_len = if self.head_offset + rd_len <= self.size { rd_len } else { self.size - self.head_offset };
            data_out[..frg1_len].copy_from_slice(&self.buffer[self.head_offset..self.head_offset + frg1_len]);
            if rd_len > self.size - self.head_offset {
                let frg2_len = rd_len - self.size + self.head_offset;
                data_out[frg1_len..frg1_len + frg2_len].copy_from_slice(&self.buffer[..frg2_len]);
            }

            if reset_head {
                self.head_offset = if rd_len > self.size - self.head_offset { rd_len - self.size + self.head_offset } else { 0 };
                if self.head_offset > self.tail_offset {
                    self.head_offset = 0;
                    self.tail_offset = 0;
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

This Rust implementation closely mirrors the behavior of the provided C code while adhering to the rules specified. The `CircularBuffer` struct is defined with appropriate fields, and all methods are implemented to replicate the functionality of their C counterparts. The use of Rust's `Vec` for the buffer allows for dynamic memory management without needing explicit calls to `malloc` and `free`.