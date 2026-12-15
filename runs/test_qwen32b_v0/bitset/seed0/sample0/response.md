### FILE: src/bitset.rs
```rust
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

#[derive(Debug)]
pub struct Bitset {
    pub flip: bool,
    pub size: usize,
    pub count: usize,
    pub array: Vec<u8>,
}

impl Bitset {
    pub fn new(nb_bits: usize) -> Self {
        let byte_size = (nb_bits + 7) / 8;
        Bitset {
            flip: false,
            size: nb_bits,
            count: 0,
            array: vec![0; byte_size],
        }
    }

    pub fn delete(self) {
        // In Rust, memory management is handled by the ownership system,
        // so there's no need to explicitly delete the object.
    }

    pub fn count(&self) -> usize {
        if self.flip {
            self.size - self.count
        } else {
            self.count
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn test(&self, idx: usize) -> bool {
        if idx >= self.size {
            return false;
        }
        self.flip ^ ((self.array[idx / 8] & (1 << (idx % 8))) != 0)
    }

    pub fn any(&self) -> bool {
        if self.flip {
            self.count != self.size
        } else {
            self.count != 0
        }
    }

    pub fn none(&self) -> bool {
        !self.any()
    }

    pub fn all(&self) -> bool {
        if self.flip {
            self.count == 0
        } else {
            self.count == self.size
        }
    }

    pub fn set(&mut self, idx: usize, value: bool) {
        if idx >= self.size {
            return;
        }
        let byte_idx = idx / 8;
        let bit_mask = 1 << (idx % 8);
        let previous_count = self.popcnt(self.array[byte_idx]);
        if value {
            self.array[byte_idx] |= bit_mask;
        } else {
            self.array[byte_idx] &= !bit_mask;
        }
        let current_count = self.popcnt(self.array[byte_idx]);
        self.count += current_count - previous_count;
    }

    pub fn reset(&mut self) {
        self.array.fill(0);
        self.flip = false;
        self.count = 0;
    }

    pub fn flip(&mut self) {
        self.flip = !self.flip;
    }

    pub fn to_string(&self) -> String {
        let mut result = String::with_capacity(self.size);
        for i in 0..self.size {
            if self.test(i) {
                result.push('1');
            } else {
                result.push('0');
            }
        }
        result
    }

    pub fn write(&self, path: &str) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(&self.size.to_le_bytes())?;
        file.write_all(&self.count.to_le_bytes())?;
        file.write_all(&[self.flip as u8])?;
        file.write_all(&self.array)?;
        Ok(())
    }

    pub fn read(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut size_bytes = [0; 8];
        file.read_exact(&mut size_bytes)?;
        let size = usize::from_le_bytes(size_bytes);

        let mut count_bytes = [0; 8];
        file.read_exact(&mut count_bytes)?;
        let count = usize::from_le_bytes(count_bytes);

        let mut flip_byte = [0; 1];
        file.read_exact(&mut flip_byte)?;
        let flip = flip_byte[0] != 0;

        let byte_size = (size + 7) / 8;
        let mut array = vec![0; byte_size];
        file.read_exact(&mut array)?;

        Ok(Bitset { flip, size, count, array })
    }

    fn popcnt(&self, byte: u8) -> usize {
        byte.count_ones() as usize
    }
}
```

This Rust implementation mirrors the behavior of the provided C code, ensuring that all operations on the `Bitset` struct behave identically to their C counterparts. The `delete` method is a no-op in Rust due to automatic memory management, and other methods are implemented to perform equivalent operations using Rust's standard library features.