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
        let mut str_out = String::new();
        let c_size = self.get_capacity();
        for i in 0..c_size {
            if self.data_size == 0 {
                str_out.push('_');
            } else if self.tail_offset < self.head_offset {
                if i > self.tail_offset && i < self.head_offset {
                    str_out.push('_');
                } else {
                    str_out.push(self.buffer[i] as char);
                }
            } else {
                if i > self.tail_offset || i < self.head_offset {
                    str_out.push('_');
                } else {
                    str_out.push(self.buffer[i] as char);
                }
            }
            if hex {
                str_out.push_str(&format!("{:02X}|", self.buffer[i]));
            } else {
                str_out.push('|');
            }
        }
        println!("CircularBuffer: {} <size {} dataSize:{}>", str_out, self.get_capacity(), self.data_size);
    }

    pub fn free(mut self) {
        self.reset();
        self.size = 0;
        self.data_size = 0;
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

        let writable_len = if length > self.size { self.size } else { length };
        let p_src = &src[(length - writable_len)..];

        let reset_head = if self.tail_offset + writable_len < self.size {
            let old_tail_offset = self.tail_offset;
            self.tail_offset += writable_len;

            if (old_tail_offset < self.head_offset) && (self.tail_offset >= self.head_offset) {
                true
            } else {
                false
            }
        } else {
            let remain_size = self.size - self.tail_offset - 1;
            let cover_size = writable_len - remain_size;

            self.tail_offset = cover_size - 1;

            self.buffer.splice(0..remain_size, p_src[remain_size..].iter().cloned());
            self.buffer.splice(self.tail_offset + 1.., p_src[..remain_size].iter().cloned());

            if (self.tail_offset < self.head_offset) || (cover_size > self.head_offset) {
                true
            } else {
                false
            }
        };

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
            self.data_size = self.tail_offset - self.head_offset + 1;
        }
    }

    pub fn inter_read(&mut self, length: usize, data_out: &mut [u8], reset_head: bool) -> usize {
        if self.data_size == 0 || length == 0 {
            return 0;
        }

        let rd_len = if length > self.data_size { self.data_size } else { length };

        let start_idx = self.head_offset;
        if start_idx <= self.tail_offset {
            data_out[..rd_len].copy_from_slice(&self.buffer[start_idx..start_idx + rd_len]);
        } else {
            let frg1_len = self.size - start_idx;
            data_out[..frg1_len].copy_from_slice(&self.buffer[start_idx..]);

            let frg2_len = rd_len - frg1_len;
            data_out[frg1_len..rd_len].copy_from_slice(&self.buffer[..frg2_len]);
        }

        if reset_head {
            self.head_offset += rd_len;
            if self.head_offset > self.tail_offset {
                self.head_offset = usize::MAX;
                self.tail_offset = usize::MAX;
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

### FILE: src/lib.rs
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let cb = CircularBuffer::new(10);
        assert_eq!(cb.size, 10);
        assert_eq!(cb.data_size, 0);
        assert_eq!(cb.tail_offset, 0);
        assert_eq!(cb.head_offset, 0);
        assert_eq!(cb.buffer.len(), 10);
    }

    #[test]
    fn test_push() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        assert_eq!(cb.data_size, 5);
        assert_eq!(cb.tail_offset, 4);
        assert_eq!(cb.head_offset, 0);
        assert_eq!(cb.buffer, vec![b'h', b'e', b'l', b'l', b'o', 0, 0, 0, 0, 0]);
    }

    #[test]
    fn test_pop() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        let mut data_out = [0u8; 5];
        let len = cb.pop(5, &mut data_out);
        assert_eq!(len, 5);
        assert_eq!(data_out, b"hello");
        assert_eq!(cb.data_size, 0);
        assert_eq!(cb.tail_offset, usize::MAX);
        assert_eq!(cb.head_offset, usize::MAX);
    }

    #[test]
    fn test_read() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        let mut data_out = [0u8; 5];
        let len = cb.read(5, &mut data_out);
        assert_eq!(len, 5);
        assert_eq!(data_out, b"hello");
        assert_eq!(cb.data_size, 5);
        assert_eq!(cb.tail_offset, 0);
        assert_eq!(cb.head_offset, 5);
    }

    #[test]
    fn test_inter_read_reset_head_true() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        let mut data_out = [0u8; 5];
        let len = cb.inter_read(5, &mut data_out, true);
        assert_eq!(len, 5);
        assert_eq!(data_out, b"hello");
        assert_eq!(cb.data_size, 0);
        assert_eq!(cb.tail_offset, usize::MAX);
        assert_eq!(cb.head_offset, usize::MAX);
    }

    #[test]
    fn test_inter_read_reset_head_false() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        let mut data_out = [0u8; 5];
        let len = cb.inter_read(5, &mut data_out, false);
        assert_eq!(len, 5);
        assert_eq!(data_out, b"hello");
        assert_eq!(cb.data_size, 5);
        assert_eq!(cb.tail_offset, 0);
        assert_eq!(cb.head_offset, 5);
    }

    #[test]
    fn test_get_size() {
        let cb = CircularBuffer::new(10);
        assert_eq!(cb.get_size(), 10);
    }

    #[test]
    fn test_print() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        cb.print(true);
    }

    #[test]
    fn test_free() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        cb.free();
        assert_eq!(cb.size, 0);
        assert_eq!(cb.data_size, 0);
        assert_eq!(cb.tail_offset, usize::MAX);
        assert_eq!(cb.head_offset, usize::MAX);
        assert_eq!(cb.buffer.len(), 0);
    }

    #[test]
    fn test_reset() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        cb.reset();
        assert_eq!(cb.data_size, 0);
        assert_eq!(cb.tail_offset, usize::MAX);
        assert_eq!(cb.head_offset, usize::MAX);
    }

    #[test]
    fn test_get_capacity() {
        let cb = CircularBuffer::new(10);
        assert_eq!(cb.get_capacity(), 10);
    }

    #[test]
    fn test_get_data_size() {
        let mut cb = CircularBuffer::new(10);
        cb.push(b"hello", 5);
        assert_eq!(cb.get_data_size(), 5);
    }
}
```