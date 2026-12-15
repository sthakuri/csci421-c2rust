### FILE: src/circular_buffer.rs
```rust
use std::fmt;

pub struct CircularBuffer {
    size: usize,
    data_size: usize,
    tail_offset: isize, // Using isize to handle -1 as invalid state
    head_offset: isize, // Using isize to handle -1 as invalid state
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
        let mut output = String::new();
        for i in 0..self.size {
            let c = if self.data_size == 0 {
                '_'
            } else if self.tail_offset < self.head_offset {
                if i > self.tail_offset as usize && i < self.head_offset as usize {
                    '_'
                } else {
                    self.buffer[i] as char
                }
            } else {
                if i > self.tail_offset as usize || i < self.head_offset as usize {
                    '_'
                } else {
                    self.buffer[i] as char
                }
            };

            if hex {
                write!(output, "{:02X}|", c as u8).unwrap();
            } else {
                write!(output, "{}|", c).unwrap();
            }
        }
        println!("CircularBuffer: {} <size {} dataSize:{}>", output, self.get_size(), self.get_data_size());
    }

    pub fn free(self) {
        // In Rust, memory management is handled automatically, so there's no need to explicitly free memory.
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
        let mut p_src = &src[0..];

        if writable_len > self.size {
            let overflow_len = writable_len - self.size;
            writable_len = self.size;
            p_src = &src[overflow_len..];
        }

        let mut reset_head = false;

        if self.tail_offset + writable_len as isize < self.size as isize {
            self.buffer[(self.tail_offset + 1) as usize..(self.tail_offset + 1 + writable_len as isize) as usize]
                .copy_from_slice(&p_src[..writable_len]);

            if self.tail_offset < self.head_offset && self.tail_offset + writable_len as isize >= self.head_offset {
                reset_head = true;
            }

            self.tail_offset += writable_len as isize;
        } else {
            let remain_size = self.size - self.tail_offset as usize - 1;
            self.buffer[(self.tail_offset + 1) as usize..(self.tail_offset + 1 + remain_size as isize) as usize]
                .copy_from_slice(&p_src[..remain_size]);

            let cover_size = writable_len - remain_size;
            self.buffer[0..cover_size].copy_from_slice(&p_src[remain_size..]);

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
                self.data_size = (self.tail_offset - self.head_offset + 1) as usize;
            } else {
                self.data_size = self.size - (self.head_offset - self.tail_offset - 1) as usize;
            }
        }
    }

    fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let mut rd_len = length;

        if self.data_size < rd_len {
            rd_len = self.data_size;
        }

        if self.head_offset <= self.tail_offset {
            data_out[..rd_len].copy_from_slice(&self.buffer[self.head_offset as usize..(self.head_offset + rd_len as isize) as usize]);

            if reset_head {
                self.head_offset += rd_len as isize;
                if self.head_offset > self.tail_offset {
                    self.head_offset = -1;
                    self.tail_offset = -1;
                }
            }
        } else {
            if self.head_offset + rd_len as isize <= self.size as isize {
                data_out[..rd_len].copy_from_slice(&self.buffer[self.head_offset as usize..(self.head_offset + rd_len as isize) as usize]);

                if reset_head {
                    self.head_offset += rd_len as isize;
                    if self.head_offset == self.size as isize {
                        self.head_offset = 0;
                    }
                }
            } else {
                let frag1_len = self.size - self.head_offset as usize;
                data_out[..frag1_len].copy_from_slice(&self.buffer[self.head_offset as usize..(self.head_offset + frag1_len as isize) as usize]);

                let frag2_len = rd_len - frag1_len;
                data_out[frag1_len..(frag1_len + frag2_len)].copy_from_slice(&self.buffer[0..frag2_len]);

                if reset_head {
                    self.head_offset = frag2_len as isize;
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

This Rust implementation closely mirrors the behavior of the provided C code while adhering to Rust's safety and idioms. Note that in Rust, memory management is automatic, so there's no explicit `free` function needed. Instead, the `free` method is a no-op. The `read` method creates a mutable clone of `self` to allow calling the `inter_read` method, which modifies the internal state. If you want to avoid cloning, you can make `read` take a `&mut self`, but this would change the API slightly.