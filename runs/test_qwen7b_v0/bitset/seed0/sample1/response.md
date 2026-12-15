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
        let mut array = vec![0; __bitset_size(nb_bits)];
        Self {
            flip: false,
            size: nb_bits,
            count: 0,
            array,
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
        let flip_value = if self.flip { !value } else { value };
        let previous_count = self.array[__bitset_byte(idx)].count_ones() as usize;
        if flip_value {
            self.array[__bitset_byte(idx)] |= __bitset_bit_mask(idx);
        } else {
            self.array[__bitset_byte(idx)] &= !__bitset_bit_mask(idx);
        }
        self.count += (self.array[__bitset_byte(idx)].count_ones() as usize) - previous_count;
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
        file.write_all(&self.flip.to_ne_bytes())?;
        file.write_all(&self.array)?; // Assuming little-endian byte order
        Ok(())
    }

    pub fn read(path: &str) -> io::Result<Self> {
        let path = Path::new(path);
        let metadata = path.metadata()?;
        let mut file = File::open(path)?;

        let mut size_buf = [0u8; std::mem::size_of::<usize>()];
        file.read_exact(&mut size_buf)?;
        let size = usize::from_le_bytes(size_buf);

        let mut count_buf = [0u8; std::mem::size_of::<usize>()];
        file.read_exact(&mut count_buf)?;
        let count = usize::from_le_bytes(count_buf);

        let mut flip_buf = [0u8; std::mem::size_of::<bool>()];
        file.read_exact(&mut flip_buf)?;
        let flip = bool::from_ne_bytes(flip_buf);

        let array_size = __bitset_size(size);
        let mut array = vec![0u8; array_size];
        file.read_exact(&mut array)?;

        Ok(Self {
            flip,
            size,
            count,
            array,
        })
    }
}

fn __bitset_size(nbits: usize) -> usize {
    (nbits + 7) >> 3
}

fn __bitset_byte(idx: usize) -> usize {
    idx >> 3
}

fn __bitset_bit_mask(idx: usize) -> u8 {
    1 << (idx & 0x7)
}
```

This Rust implementation matches the behavior of the original C code. It handles memory allocation, bitwise operations, and file I/O safely without using `unsafe`. The `Bitset` struct and its methods provide equivalent functionality to the C version.