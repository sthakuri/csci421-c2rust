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
    // Helper function to calculate the number of bytes needed to store a number of bits
    fn bitset_size(nbits: usize) -> usize {
        (nbits + 7) >> 3
    }

    // Helper function to get the index of the bit in bitset->array
    fn bitset_byte(idx: usize) -> usize {
        idx >> 3
    }

    // Helper function to get the bit mask
    fn bitset_bit_mask(idx: usize) -> u8 {
        1 << ((idx & 0x7) as u8)
    }

    pub fn new(nb_bits: usize) -> Self {
        let size = Self::bitset_size(nb_bits);
        Bitset {
            flip: false,
            size: nb_bits,
            count: 0,
            array: vec![0; size],
        }
    }

    pub fn delete(self) {
        // In Rust, memory management is handled automatically, so we don't need to explicitly free memory.
        // The destructor will handle it when the Bitset goes out of scope.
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
        self.flip ^ (self.array[Self::bitset_byte(idx)] & Self::bitset_bit_mask(idx) != 0)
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
        let flip_value = if self.flip { !value } else { value };
        let byte_idx = Self::bitset_byte(idx);
        let mask = Self::bitset_bit_mask(idx);
        let previous_count = self.array[byte_idx].count_ones() as usize;
        if flip_value {
            self.array[byte_idx] |= mask;
        } else {
            self.array[byte_idx] &= !mask;
        }
        self.count += self.array[byte_idx].count_ones() as usize - previous_count;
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
        let mut size_buffer = [0; std::mem::size_of::<usize>()];
        let mut count_buffer = [0; std::mem::size_of::<usize>()];
        let mut flip_buffer = [0; std::mem::size_of::<u8>()];

        file.read_exact(&mut size_buffer)?;
        file.read_exact(&mut count_buffer)?;
        file.read_exact(&mut flip_buffer)?;

        let size = usize::from_le_bytes(size_buffer);
        let count = usize::from_le_bytes(count_buffer);
        let flip = flip_buffer[0] != 0;

        let mut array = vec![0; Self::bitset_size(size)];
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

This Rust implementation mirrors the behavior of the provided C code, adhering to the rules specified. It uses Rust's standard library for file handling and memory management, ensuring safety without the use of `unsafe` code.