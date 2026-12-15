### FILE: src/bitset.rs
```rust
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

/// Represents a bitset.
#[derive(Debug, Clone)]
pub struct Bitset {
    pub flip: bool,
    pub size: usize,
    pub count: usize,
    pub array: Vec<u8>,
}

impl Bitset {
    /// Creates a new bitset with the specified number of bits.
    pub fn new(nb_bits: usize) -> Self {
        let size = nb_bits / 8 + if nb_bits % 8 > 0 { 1 } else { 0 };
        Bitset {
            flip: false,
            size,
            count: 0,
            array: vec![0; size],
        }
    }

    /// Deletes the bitset.
    pub fn delete(self) {}

    /// Returns the number of bits set in the bitset.
    pub fn count(&self) -> usize {
        if self.flip {
            self.size - self.count
        } else {
            self.count
        }
    }

    /// Returns the total number of bits in the bitset.
    pub fn size(&self) -> usize {
        self.size * 8
    }

    /// Checks if the bit at the specified index is set.
    pub fn test(&self, idx: usize) -> bool {
        let byte_idx = idx / 8;
        let bit_idx = idx % 8;
        let mask = 1 << bit_idx;
        (self.array[byte_idx] & mask) != 0 ^ self.flip
    }

    /// Checks if any bits are set in the bitset.
    pub fn any(&self) -> bool {
        if self.flip {
            self.count != self.size
        } else {
            self.count != 0
        }
    }

    /// Checks if no bits are set in the bitset.
    pub fn none(&self) -> bool {
        !self.any()
    }

    /// Checks if all bits are set in the bitset.
    pub fn all(&self) -> bool {
        if self.flip {
            self.count == 0
        } else {
            self.count == self.size
        }
    }

    /// Sets or clears the bit at the specified index.
    pub fn set(&mut self, idx: usize, value: bool) {
        let byte_idx = idx / 8;
        let bit_idx = idx % 8;
        let mask = 1 << bit_idx;
        if value ^ self.flip {
            self.array[byte_idx] |= mask;
            self.count += 1;
        } else {
            self.array[byte_idx] &= !mask;
            self.count -= 1;
        }
    }

    /// Clears all bits in the bitset.
    pub fn reset(&mut self) {
        self.array.fill(0);
        self.flip = false;
        self.count = 0;
    }

    /// Flips the state of the bitset.
    pub fn flip(&mut self) {
        self.flip = !self.flip;
    }

    /// Converts the bitset to a string representation.
    pub fn to_string(&self) -> String {
        let mut result = String::with_capacity(self.size);
        for i in 0..self.size {
            result.push(if self.test(i) { '1' } else { '0' });
        }
        result
    }

    /// Writes the bitset to a file.
    pub fn write(&self, path: &str) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(&self.size.to_le_bytes())?;
        file.write_all(&self.count.to_le_bytes())?;
        file.write_all(&self.flip.to_le_bytes())?;
        file.write_all(&self.array)??;
        Ok(())
    }

    /// Reads the bitset from a file.
    pub fn read(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut size_bytes = [0; std::mem::size_of::<usize>()];
        file.read_exact(&mut size_bytes)?;
        let size = u64::from_le_bytes(size_bytes) as usize;
        let mut count_bytes = [0; std::mem::size_of::<usize>()];
        file.read_exact(&mut count_bytes)?;
        let count = u64::from_le_bytes(count_bytes) as usize;
        let mut flip_bytes = [0; std::mem::size_of::<bool>()];
        file.read_exact(&mut flip_bytes)?;
        let flip = bool::from_le_bytes(flip_bytes);
        let array = vec![0; size];
        Ok(Bitset {
            flip,
            size,
            count,
            array,
        })
    }
}
```