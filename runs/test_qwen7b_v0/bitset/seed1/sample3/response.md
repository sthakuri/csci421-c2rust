### FILE: src/bitset.rs
```rust
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Bitset {
    pub flip: bool,
    pub size: usize,
    pub count: usize,
    pub array: Vec<u8>,
}

fn __bitset_size(nbits: usize) -> usize {
    (nbits + 7) / 8
}

fn __bitset_byte(idx: usize) -> usize {
    idx / 8
}

fn __bitset_bit_mask(idx: usize) -> u8 {
    1 << (idx % 8)
}

impl Bitset {
    pub fn new(nb_bits: usize) -> Self {
        let size = __bitset_size(nb_bits);
        Bitset {
            flip: false,
            size,
            count: 0,
            array: vec![0; size],
        }
    }

    pub fn delete(self) {}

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
        self.flip ^ ((self.array[__bitset_byte(idx)] & __bitset_bit_mask(idx)) != 0)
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
        let byte_idx = __bitset_byte(idx);
        let bit_idx = __bitset_bit_mask(idx);
        let previous_count = self.array[byte_idx].count_ones();
        if value {
            self.array[byte_idx] |= bit_idx;
        } else {
            self.array[byte_idx] &= !bit_idx;
        }
        self.count += (self.array[byte_idx].count_ones() - previous_count) as usize;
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
        let mut buffer = [0u8; std::mem::size_of::<usize>()];
        file.read_exact(&mut buffer)?;
        let size = usize::from_le_bytes(buffer);
        let mut buffer = [0u8; std::mem::size_of::<usize>()];
        file.read_exact(&mut buffer)?;
        let count = usize::from_le_bytes(buffer);
        let mut buffer = [0u8; std::mem::size_of::<bool>()];
        file.read_exact(&mut buffer)?;
        let flip = bool::from_le_bytes(buffer);
        let mut array = vec![0u8; size];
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

This Rust implementation mirrors the functionality of the provided C code. It uses bitwise operations to manage the bitset efficiently and provides methods to create, manipulate, and serialize/deserialize bitsets.