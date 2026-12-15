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
        // In Rust, memory management is handled automatically, so we don't need to manually free memory.
        drop(self);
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
            panic!("Index out of bounds");
        }
        self.flip ^ (self.array[idx / 8] & (1 << (idx % 8))) != 0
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
            panic!("Index out of bounds");
        }
        let byte_idx = idx / 8;
        let bit_mask = 1 << (idx % 8);
        let was_set = self.array[byte_idx] & bit_mask != 0;
        let flip_value = if self.flip { !value } else { value };
        if flip_value {
            self.array[byte_idx] |= bit_mask;
            if !was_set {
                self.count += 1;
            }
        } else {
            self.array[byte_idx] &= !bit_mask;
            if was_set {
                self.count -= 1;
            }
        }
    }

    pub fn reset(&mut self) {
        self.array.fill(0);
        self.flip = false;
        self.count = 0;
    }

    pub fn flip(&mut self) {
        self.flip = !self.flip;
        self.count = self.size - self.count;
    }

    pub fn to_string(&self) -> String {
        let mut result = String::with_capacity(self.size);
        for i in 0..self.size {
            result.push(if self.test(i) { '1' } else { '0' });
        }
        result
    }

    pub fn write(&self, path: &str) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(&self.size.to_le_bytes())?;
        file.write_all(&self.count.to_le_bytes())?;
        file.write_all(&self.flip.to_le_bytes())?;
        file.write_all(&self.array)?;
        Ok(())
    }

    pub fn read(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut size_bytes = [0; 8];
        let mut count_bytes = [0; 8];
        let mut flip_bytes = [0; 1];
        
        file.read_exact(&mut size_bytes)?;
        file.read_exact(&mut count_bytes)?;
        file.read_exact(&mut flip_bytes)?;

        let size = usize::from_le_bytes(size_bytes);
        let count = usize::from_le_bytes(count_bytes);
        let flip = flip_bytes[0] != 0;
        let byte_size = (size + 7) / 8;
        let mut array = vec![0; byte_size];
        
        file.read_exact(&mut array)?;

        Ok(Bitset {
            flip,
            size,
            count,
            array,
        })
    }
}
```

This Rust implementation mirrors the behavior of the C code while adhering to Rust's safety guarantees and idioms. The `delete` method is not explicitly needed in Rust due to automatic memory management, but it's kept for symmetry with the C API.