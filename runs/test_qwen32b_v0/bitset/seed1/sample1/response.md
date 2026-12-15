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
        // In Rust, memory management is handled automatically, so there's no need to manually free memory.
        // Dropping self will automatically clean up the allocated vector.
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
        self.flip ^ ((self.array[idx >> 3] & (1 << (idx & 7))) != 0)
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
        let byte_index = idx >> 3;
        let bit_mask = 1 << (idx & 7);
        let previous_count = self.array[byte_index].count_ones();
        if self.flip {
            if !value {
                self.array[byte_index] |= bit_mask;
            } else {
                self.array[byte_index] &= !bit_mask;
            }
        } else {
            if value {
                self.array[byte_index] |= bit_mask;
            } else {
                self.array[byte_index] &= !bit_mask;
            }
        }
        let current_count = self.array[byte_index].count_ones();
        self.count += (current_count as isize - previous_count as isize) as usize;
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
            result.push(if self.test(i) { '1' } else { '0' });
        }
        result
    }

    pub fn write(&self, path: &str) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(&self.size.to_le_bytes())?;
        file.write_all(&self.count.to_le_bytes())?;
        file.write_all(&u8::from(self.flip).to_le_bytes())?;
        file.write_all(&self.array)?;
        Ok(())
    }

    pub fn read(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut size_buffer = [0; 8];
        let mut count_buffer = [0; 8];
        let mut flip_buffer = [0; 1];

        file.read_exact(&mut size_buffer)?;
        file.read_exact(&mut count_buffer)?;
        file.read_exact(&mut flip_buffer)?;

        let size = usize::from_le_bytes(size_buffer);
        let count = usize::from_le_bytes(count_buffer);
        let flip = flip_buffer[0] != 0;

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

This Rust implementation mirrors the behavior of the provided C code while adhering to Rust's safety guarantees and idioms. It uses `Vec<u8>` for dynamic arrays and handles file I/O using Rust's standard library. The `delete` method is not needed in Rust due to automatic memory management. The `test`, `any`, `none`, `all`, `set`, `reset`, and `flip` methods implement the logic from the C code, adjusted for Rust's type system and error handling.