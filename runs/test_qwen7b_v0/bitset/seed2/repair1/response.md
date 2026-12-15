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
        Bitset {
            flip: false,
            size: nb_bits,
            count: 0,
            array: vec![0u8; __bitset_size(nb_bits)],
        }
    }

    pub fn delete(mut self) {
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
        let byte_idx = __bitset_byte(idx);
        let bit_mask = __bitset_bit_mask(idx);
        (self.array[byte_idx] & bit_mask) != 0 != self.flip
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
        let bit_mask = __bitset_bit_mask(idx);
        let previous_count = self.array[byte_idx].count_ones();
        if value != self.flip {
            self.array[byte_idx] |= bit_mask;
        } else {
            self.array[byte_idx] &= !bit_mask;
        }
        let current_count = self.array[byte_idx].count_ones();
        self.count += (current_count as usize) - (previous_count as usize);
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
        let mut file = File::create(Path::new(path))? ;
        file.write_all(&self.size.to_le_bytes())?;
        file.write_all(&self.count.to_le_bytes())?;
        file.write_all(&self.flip.to_le_bytes())?;
        file.write_all(&self.array)?;
        Ok(())
    }

    pub fn read(path: &str) -> io::Result<Bitset> {
        let mut file = File::open(Path::new(path))? ;
        let mut size_bytes = [0u8; std::mem::size_of::<usize>()];
        file.read_exact(&mut size_bytes)?;
        let size = usize::from_le_bytes(size_bytes);

        let mut count_bytes = [0u8; std::mem::size_of::<usize>()];
        file.read_exact(&mut count_bytes)?;
        let count = usize::from_le_bytes(count_bytes);

        let mut flip_bytes = [0u8; std::mem::size_of::<bool>()];
        file.read_exact(&mut flip_bytes)?;
        let flip = bool::from_le_bytes(flip_bytes);

        let mut array = vec![0u8; __bitset_size(size)];
        file.read_exact(&mut array)?;

        Ok(Bitset {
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

### FILE: src/include/cborg/bitset.h
```c
/*
 * Copyright (c) 2020 Adil Benhlal <adil.benhlal@outlook.fr>
 *
 * bitset is free software; you can redistribute it and/or modify
 * it under the terms of the MIT license. See LICENSE for details.
 */

#ifndef _CBORG_BITSET_H
#define _CBORG_BITSET_H

#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

// Returns the number of bytes needed to store a number of bits
#define __bitset_size(nbits) ((nbits + 7) >> 3)

// Returns the index of the bit in bitset->array (=idx/8)
#define __bitset_byte(idx) ((idx) >> 3)

// Returns the bit mask
#define __bitset_bit_mask(idx) (1 << ((idx)&0x7))

// TODO: format bitset using cbor
// TODO: bitset thread-safe

typedef struct bitset_t {
  bool flip;
  size_t size;
  size_t count;
  uint8_t *array;
} bitset_t;

bitset_t *cb_bitset_new(size_t nb_bits);

void cb_bitset_delete(bitset_t *bs);

size_t cb_bitset_count(bitset_t *bs);

size_t cb_bitset_size(bitset_t *bs);

bool cb_bitset_test(bitset_t *bs, size_t idx);

bool cb_bitset_any(bitset_t *bs);

bool cb_bitset_none(bitset_t *bs);

bool cb_bitset_all(bitset_t *bs);

void cb_bitset_set(bitset_t *bs, size_t idx, bool value);

void cb_bitset_reset(bitset_t *bs);

void cb_bitset_flip(bitset_t *bs);

char *cb_bitset_to_string(bitset_t *bs);

void cb_bitset_write(bitset_t *bs, const char *path);

bitset_t *cb_bitset_read(const char *path);

#endif
```