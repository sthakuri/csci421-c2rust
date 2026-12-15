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
        // In Rust, memory management is handled automatically, so we don't need to explicitly delete.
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
        let byte_index = idx / 8;
        let bit_mask = 1 << (idx % 8);
        let previous_count = self.array[byte_index].count_ones();
        if value {
            self.array[byte_index] |= bit_mask;
        } else {
            self.array[byte_index] &= !bit_mask;
        }
        let new_count = self.array[byte_index].count_ones();
        self.count += (new_count - previous_count) as usize;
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
        file.write_all(&self.flip.to_le_bytes())?;
        file.write_all(&self.array)?;
        Ok(())
    }

    pub fn read(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut size_bytes = [0; std::mem::size_of::<usize>()];
        let mut count_bytes = [0; std::mem::size_of::<usize>()];
        let mut flip_bytes = [0; std::mem::size_of::<bool>()];

        file.read_exact(&mut size_bytes)?;
        file.read_exact(&mut count_bytes)?;
        file.read_exact(&mut flip_bytes)?;

        let size = usize::from_le_bytes(size_bytes);
        let count = usize::from_le_bytes(count_bytes);
        let flip = bool::from_le_bytes(flip_bytes);

        let byte_size = (size + 7) / 8;
        let mut array = vec![0; byte_size];
        file.read_exact(&mut array)?;

        Ok(Bitset { flip, size, count, array })
    }
}
```

This Rust implementation mirrors the behavior of the original C code, adhering to the rules and constraints provided. It handles bit manipulation, file I/O, and ensures that the `Bitset` struct behaves correctly according to the specified interface.