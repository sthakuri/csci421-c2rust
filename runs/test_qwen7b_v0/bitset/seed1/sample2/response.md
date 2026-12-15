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
        let size_in_bytes = (nb_bits + 7) / 8;
        Bitset {
            flip: false,
            size: nb_bits,
            count: 0,
            array: vec![0; size_in_bytes],
        }
    }

    pub fn delete(self) {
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
        let byte_idx = idx >> 3;
        let bit_idx = idx & 0x7;
        (self.array[byte_idx] & (1 << bit_idx)) != 0 ^ self.flip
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
        let byte_idx = idx >> 3;
        let bit_idx = idx & 0x7;
        let mask = 1 << bit_idx;
        if value != self.test(idx) {
            if value {
                self.array[byte_idx] |= mask;
                self.count += 1;
            } else {
                self.array[byte_idx] &= !mask;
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

    pub fn read(path: &str) -> io::Result<Bitset> {
        let mut file = File::open(path)?;
        let mut size_bytes = [0; std::mem::size_of::<usize>()];
        file.read_exact(&mut size_bytes)?;
        let size = usize::from_le_bytes(size_bytes);
        let mut count_bytes = [0; std::mem::size_of::<usize>()];
        file.read_exact(&mut count_bytes)?;
        let count = usize::from_le_bytes(count_bytes);
        let mut flip_bytes = [0; std::mem::size_of::<bool>()];
        file.read_exact(&mut flip_bytes)?;
        let flip = bool::from_le_bytes(flip_bytes);
        let size_in_bytes = (size + 7) / 8;
        let mut array = vec![0; size_in_bytes];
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