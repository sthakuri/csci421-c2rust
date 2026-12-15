### FILE: src/circular_buffer.rs

```rust
use std::mem::swap;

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
        let actual_length = self.inter_read(length, data_out, true);
        self.data_size -= actual_length;
        actual_length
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
            if self.data_size == 0 {
                str_buffer.push('_');
            } else if self.tail_offset < self.head_offset {
                if i > self.tail_offset && i < self.head_offset {
                    str_buffer.push('_');
                } else {
                    str_buffer.push(b[i] as char);
                }
            } else {
                if i > self.tail_offset || i < self.head_offset {
                    str_buffer.push('_');
                } else {
                    str_buffer.push(b[i] as char);
                }
            }
            if hex {
                str_buffer.push_str(&format!("{:02X}|", b[i]));
            } else {
                str_buffer.push('|');
            }
        }

        println!("CircularBuffer: {} <size {}, dataSize:{}>", str_buffer, self.get_capacity(), self.data_size);
    }

    pub fn free(self) {
        drop(self);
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
        let writable_len = length.min(self.size - self.data_size);
        let src_start = length.saturating_sub(writable_len);
        let cover_size = writable_len.saturating_sub(self.size - self.tail_offset - 1);

        if self.tail_offset + writable_len < self.size {
            swap(&mut self.buffer[self.tail_offset + 1..self.tail_offset + writable_len + 1], &mut src[src_start..src_start + writable_len]);
        } else {
            let remain_size = self.size - self.tail_offset - 1;
            swap(&mut self.buffer[self.tail_offset + 1..self.tail_offset + remain_size + 1], &mut src[src_start..src_start + remain_size]);

            swap(&mut self.buffer[..cover_size], &mut src[src_start + remain_size..src_start + writable_len]);
        }

        if self.head_offset == 0 {
            self.head_offset = 1;
        }

        self.tail_offset = (self.tail_offset + writable_len) % self.size;
        self.data_size += writable_len;
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        let actual_length = length.min(self.data_size);
        let head_offset = self.head_offset;
        let tail_offset = self.tail_offset;

        if head_offset <= tail_offset {
            swap(&mut data_out[..actual_length], &mut self.buffer[head_offset..head_offset + actual_length]);
        } else {
            let frag1_len = self.size - head_offset;
            swap(&mut data_out[..frag1_len], &mut self.buffer[head_offset..head_offset + frag1_len]);

            let frag2_len = actual_length - frag1_len;
            swap(&mut data_out[frag1_len..actual_length], &mut self.buffer[..frag2_len]);
        }

        if reset_head {
            self.head_offset = (self.head_offset + actual_length) % self.size;
            if self.head_offset == self.tail_offset {
                self.head_offset = 0;
                self.tail_offset = 0;
            }
        }

        actual_length
    }

    pub fn get_data_size(&self) -> usize {
        self.data_size
    }
}
```