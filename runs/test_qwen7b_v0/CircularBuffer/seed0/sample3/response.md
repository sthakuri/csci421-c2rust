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
        let c_size = self.data_size;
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
                write!(str_buffer, "{:02X}|", c).unwrap();
            } else {
                write!(str_buffer, "{}|", c).unwrap();
            }
        }

        println!("CircularBuffer: {} <size {} dataSize:{}>", str_buffer, self.size, self.data_size);
    }

    pub fn free(mut self) {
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
        let mut writable_len = length;
        let p_src = src;

        if writable_len > self.size {
            let overflow_len = writable_len - self.size;
            writable_len = self.size;
            p_src = &src[overflow_len..];
        }

        let mut reset_head = false;

        if self.tail_offset + writable_len < self.size {
            self.buffer[self.tail_offset + 1..self.tail_offset + 1 + writable_len].copy_from_slice(p_src);

            if (self.tail_offset < self.head_offset) && (self.tail_offset + writable_len >= self.head_offset) {
                reset_head = true;
            }

            self.tail_offset += writable_len;
        } else {
            let remain_size = self.size - self.tail_offset - 1;
            self.buffer[self.tail_offset + 1..self.tail_offset + 1 + remain_size].copy_from_slice(&p_src[..remain_size]);

            let cover_size = writable_len - remain_size;
            self.buffer[..cover_size].copy_from_slice(&p_src[remain_size..remain_size + cover_size]);

            if self.tail_offset < self.head_offset {
                reset_head = true;
            } else {
                if cover_size > self.head_offset {
                    reset_head = true;
                }
            }

            self.tail_offset = cover_size - 1;
        }

        if self.head_offset == usize::MAX {
            self.head_offset = 0;
        }

        if reset_head {
            if self.tail_offset + 1 < self.size {
                self.head_offset = self.tail_offset + 1;
            } else {
                self.head_offset = 0;
            }

            self.data_size = self.size;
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

        let rd_len = length.min(self.data_size);

        if self.head_offset <= self.tail_offset {
            data_out.copy_from_slice(&self.buffer[self.head_offset..self.head_offset + rd_len]);
        } else {
            let frg1_len = self.size - self.head_offset;
            data_out[..frg1_len].copy_from_slice(&self.buffer[self.head_offset..self.head_offset + frg1_len]);

            let frg2_len = rd_len - frg1_len;
            data_out[frg1_len..frg1_len + frg2_len].copy_from_slice(&self.buffer[..frg2_len]);
        }

        if reset_head {
            if self.head_offset + rd_len <= self.size {
                self.head_offset += rd_len;
                if self.head_offset == self.size {
                    self.head_offset = 0;
                }
            } else {
                self.head_offset = rd_len - self.size;
                if self.head_offset > self.tail_offset {
                    self.head_offset = usize::MAX;
                    self.tail_offset = usize::MAX;
                }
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