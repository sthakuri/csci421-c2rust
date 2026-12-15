### FILE: src/circular_buffer.rs
```rust
use std::vec::Vec;

pub struct CircularBuffer {
    size: usize,
    data_size: usize,
    tail_offset: isize,
    head_offset: isize,
    buffer: Vec<u8>,
}

impl CircularBuffer {
    pub fn new(size: usize) -> Self {
        CircularBuffer {
            size,
            data_size: 0,
            tail_offset: -1,
            head_offset: -1,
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
        let mut str_buffer = String::with_capacity(2 * self.size + 1);
        for i in 0..self.size {
            if self.data_size == 0 {
                str_buffer.push('_');
            } else if self.tail_offset < self.head_offset {
                if i as isize > self.tail_offset && i as isize < self.head_offset {
                    str_buffer.push('_');
                } else {
                    str_buffer.push(self.buffer[i] as char);
                }
            } else {
                if i as isize > self.tail_offset || i as isize < self.head_offset {
                    str_buffer.push('_');
                } else {
                    str_buffer.push(self.buffer[i] as char);
                }
            }
            if hex {
                write!(str_buffer, "{:02X}|", self.buffer[i]).unwrap();
            } else {
                str_buffer.push('|');
            }
        }
        println!("CircularBuffer: {} <size {}, dataSize:{}>", str_buffer, self.size, self.data_size);
    }

    pub fn free(self) {
        // In Rust, dropping the struct automatically frees the memory
    }

    pub fn reset(&mut self) {
        self.head_offset = -1;
        self.tail_offset = -1;
        self.data_size = 0;
    }

    pub fn get_capacity(&self) -> usize {
        self.size
    }

    pub fn push(&mut self, src: &[u8], length: usize) {
        let writable_len = if length > self.size { self.size } else { length };
        let p_src = &src[..writable_len];

        let reset_head = if self.tail_offset as usize + writable_len < self.size {
            self.tail_offset += writable_len as isize;
            if self.tail_offset < self.head_offset && self.tail_offset as usize + writable_len >= self.head_offset as usize {
                true
            } else {
                false
            }
        } else {
            let remain_size = self.size - self.tail_offset as usize - 1;
            self.tail_offset += remain_size as isize;
            let cover_size = writable_len - remain_size;
            self.tail_offset = cover_size as isize - 1;
            if self.tail_offset < self.head_offset || cover_size > self.head_offset as usize {
                true
            } else {
                false
            }
        };

        if self.head_offset == -1 {
            self.head_offset = 0;
        }

        if reset_head {
            if self.tail_offset as usize + 1 < self.size {
                self.head_offset = self.tail_offset + 1;
            } else {
                self.head_offset = 0;
            }
            self.data_size = self.size;
        } else {
            if self.tail_offset as usize >= self.head_offset as usize {
                self.data_size = self.tail_offset as usize - self.head_offset as usize + 1;
            } else {
                self.data_size = self.size - (self.head_offset as usize - self.tail_offset as usize - 1);
            }
        }

        self.buffer[self.tail_offset as usize % self.size..][..writable_len].copy_from_slice(p_src);
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let rd_len = if self.data_size < length { self.data_size } else { length };

        if self.head_offset <= self.tail_offset {
            if !data_out.is_empty() {
                data_out[..rd_len].copy_from_slice(&self.buffer[(self.head_offset as usize)..][(self.head_offset as usize + rd_len) % self.size]);
            }

            if reset_head {
                self.head_offset += rd_len as isize;
                if self.head_offset > self.tail_offset {
                    self.head_offset = -1;
                    self.tail_offset = -1;
                }
            }
        } else {
            let frg1_len = if self.head_offset as usize + rd_len <= self.size {
                self.head_offset as usize + rd_len
            } else {
                self.size
            };
            if !data_out.is_empty() {
                data_out[..frg1_len - self.head_offset as usize].copy_from_slice(&self.buffer[(self.head_offset as usize)..]);
            }

            let frg2_len = rd_len - frg1_len;
            if !data_out.is_empty() {
                data_out[frg1_len - self.head_offset as usize..].copy_from_slice(&self.buffer[..frg2_len]);
            }

            if reset_head {
                self.head_offset = frg2_len as isize;
                if self.head_offset > self.tail_offset {
                    self.head_offset = -1;
                    self.tail_offset = -1;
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