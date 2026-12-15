### FILE: src/circular_buffer.rs
```rust
use std::fmt;

pub struct CircularBuffer {
    size: usize,
    data_size: usize,
    tail_offset: isize, // Using isize to allow negative values for initial state
    head_offset: isize, // Using isize to allow negative values for initial state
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
        let mut this = self.clone();
        this.inter_read(length, data_out, false)
    }

    pub fn get_size(&self) -> usize {
        self.size
    }

    pub fn print(&self, hex: bool) {
        let mut content = String::with_capacity(self.size * 2 + 1);
        for i in 0..self.size {
            if self.data_size == 0 {
                content.push('_');
            } else if self.tail_offset < self.head_offset {
                if i > self.tail_offset as usize && i < self.head_offset as usize {
                    content.push('_');
                } else {
                    if hex {
                        write!(&mut content, "{:02X}|", self.buffer[i]).unwrap();
                    } else {
                        write!(&mut content, "{}|", self.buffer[i] as char).unwrap();
                    }
                }
            } else {
                if i > self.tail_offset as usize || i < self.head_offset as usize {
                    content.push('_');
                } else {
                    if hex {
                        write!(&mut content, "{:02X}|", self.buffer[i]).unwrap();
                    } else {
                        write!(&mut content, "{}|", self.buffer[i] as char).unwrap();
                    }
                }
            }
        }
        println!("CircularBuffer: {} <size {} dataSize:{}>", content, self.get_size(), self.get_data_size());
    }

    pub fn free(self) {
        // In Rust, memory management is handled automatically, so there's no need to explicitly free memory.
        // However, we can simply drop the instance.
        drop(self);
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
        if length == 0 {
            return;
        }

        let mut writable_len = length;
        let mut p_src = src;

        if writable_len > self.size {
            let overflow_len = writable_len - self.size;
            writable_len = self.size;
            p_src = &src[overflow_len..];
        }

        let mut reset_head = false;

        if self.tail_offset + writable_len as isize < self.size as isize {
            self.buffer[(self.tail_offset + 1) as usize..(self.tail_offset + writable_len as isize + 1) as usize]
                .copy_from_slice(&p_src[..writable_len]);
            if (self.tail_offset < self.head_offset) && (self.tail_offset + writable_len as isize >= self.head_offset) {
                reset_head = true;
            }
            self.tail_offset += writable_len as isize;
        } else {
            let remain_size = self.size - self.tail_offset as usize - 1;
            self.buffer[(self.tail_offset + 1) as usize..(self.tail_offset + remain_size + 1) as usize]
                .copy_from_slice(&p_src[..remain_size]);
            let cover_size = writable_len - remain_size;
            self.buffer[..cover_size].copy_from_slice(&p_src[remain_size..]);

            if self.tail_offset < self.head_offset {
                reset_head = true;
            } else {
                if cover_size > self.head_offset as usize {
                    reset_head = true;
                }
            }

            self.tail_offset = cover_size as isize - 1;
        }

        if self.head_offset == -1 {
            self.head_offset = 0;
        }

        if reset_head {
            if self.tail_offset + 1 < self.size as isize {
                self.head_offset = self.tail_offset + 1;
            } else {
                self.head_offset = 0;
            }
            self.data_size = self.size;
        } else {
            if self.tail_offset >= self.head_offset {
                self.data_size = self.tail_offset as usize - self.head_offset as usize + 1;
            } else {
                self.data_size = self.size - (self.head_offset as usize - self.tail_offset as usize - 1);
            }
        }
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let mut rd_len = length;

        if self.data_size < rd_len {
            rd_len = self.data_size;
        }

        if self.head_offset <= self.tail_offset {
            data_out[..rd_len].copy_from_slice(&self.buffer[self.head_offset as usize..(self.head_offset as usize + rd_len)]);
            if reset_head {
                self.head_offset += rd_len as isize;
                if self.head_offset > self.tail_offset {
                    self.head_offset = -1;
                    self.tail_offset = -1;
                }
            }
        } else {
            if self.head_offset as usize + rd_len <= self.size {
                data_out[..rd_len].copy_from_slice(&self.buffer[self.head_offset as usize..(self.head_offset as usize + rd_len)]);
                if reset_head {
                    self.head_offset += rd_len as isize;
                    if self.head_offset == self.size as isize {
                        self.head_offset = 0;
                    }
                }
            } else {
                let frg1_len = self.size - self.head_offset as usize;
                data_out[..frg1_len].copy_from_slice(&self.buffer[self.head_offset as usize..]);
                let frg2_len = rd_len - frg1_len;
                data_out[frg1_len..(frg1_len + frg2_len)].copy_from_slice(&self.buffer[..frg2_len]);
                if reset_head {
                    self.head_offset = frg2_len as isize;
                    if self.head_offset > self.tail_offset {
                        self.head_offset = -1;
                        self.tail_offset = -1;
                    }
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

This Rust implementation mirrors the behavior of the original C code while adhering to Rust's safety and idioms. It uses a `Vec<u8>` to represent the buffer and handles all operations without using `unsafe` code.