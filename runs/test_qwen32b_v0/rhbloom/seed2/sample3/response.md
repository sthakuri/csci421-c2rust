### FILE: src/rhbloom.rs
```rust
// Import necessary modules
use std::f64::consts::LN2;

// Define the RHBloom struct
pub struct RHBloom {
    count: usize,
    nbuckets: usize,
    buckets: Vec<u64>,
    k: usize,
    m: usize,
    bits: Vec<u8>,
}

// Constants for bit manipulation
const KEY_MASK: u64 = 0xFFFFFFFFFFFFFF; // 56 bits for the key
const DIB_SHIFT: usize = 56;

// Implement the RHBloom struct
impl RHBloom {
    pub fn new(n: usize, p: f64) -> Self {
        let mut n = n;
        if n < 16 {
            n = 16;
        }

        // Calculate the total number of bits needed
        let m = (n as f64 * p.ln() / (-LN2).ln()).ceil() as usize;

        // Calculate the bits per key
        let k = (((m as f64 / n as f64) * LN2).round()) as usize;

        // Adjust the number of bits to the nearest power of two
        let mut m0 = 2;
        while m0 < m {
            m0 *= 2;
        }
        let k0 = ((m as f64 / m0 as f64 * k as f64).round()) as usize;

        RHBloom {
            count: 0,
            nbuckets: 0,
            buckets: Vec::new(),
            k: k0,
            m: m0,
            bits: Vec::new(),
        }
    }

    pub fn memsize(&self) -> usize {
        let base_size = std::mem::size_of::<Self>();
        let buckets_size = self.nbuckets * std::mem::size_of::<u64>();
        let bits_size = self.bits.len();
        base_size + buckets_size + bits_size
    }

    pub fn clear(&mut self) {
        if !self.bits.is_empty() {
            self.bits.fill(0);
        } else if !self.buckets.is_empty() {
            self.buckets.fill(0);
            self.count = 0;
        }
    }

    pub fn upgraded(&self) -> bool {
        !self.bits.is_empty()
    }

    pub fn testadd(&mut self, key: u64, add: bool) -> bool {
        let key = key & KEY_MASK;
        for i in 0..self.k {
            let j = (key & (self.m - 1)) as usize;
            if add {
                self.bits[j / 8] |= 1 << (j % 8);
            } else if (self.bits[j / 8] & (1 << (j % 8))) == 0 {
                return false;
            }
            key = key.wrapping_mul(0x94d049bb133111eb);
            key ^= key >> 31;
        }
        true
    }

    pub fn free(&mut self) {
        self.buckets.clear();
        self.bits.clear();
    }

    pub fn mix(key: u64) -> u64 {
        let mut key = key;
        key ^= key >> 30;
        key = key.wrapping_mul(0xbf58476d1ce4e5b9);
        key ^= key >> 27;
        key = key.wrapping_mul(0x94d049bb133111eb);
        key ^= key >> 31;
        key
    }

    pub fn grow(&mut self) -> bool {
        let nbuckets_old = self.nbuckets;
        let buckets_old = std::mem::take(&mut self.buckets);

        let nbuckets_new = if nbuckets_old == 0 { 16 } else { nbuckets_old * 2 };
        if nbuckets_new * 8 >= self.m >> 3 {
            // Upgrade to bloom filter
            self.bits.resize(self.m >> 3, 0);
            self.count = 0;
            self.nbuckets = 0;
            for &bucket in &buckets_old {
                if Self::dib(bucket) != 0 {
                    self.testadd(Self::key(bucket), true);
                }
            }
        } else {
            self.buckets.resize(nbuckets_new, 0);
            self.count = 0;
            for &bucket in &buckets_old {
                if Self::dib(bucket) != 0 {
                    self.addkey(Self::key(bucket));
                }
            }
        }
        true
    }

    pub fn add(&mut self, key: u64) -> bool {
        let key = Self::mix(key);
        loop {
            if !self.bits.is_empty() {
                self.testadd(key, true);
                return true;
            }
            if self.count == self.nbuckets >> 1 {
                if !self.grow() {
                    return false;
                }
                continue;
            }
            break;
        }
        self.addkey(key)
    }

    pub fn addkey(&mut self, key: u64) -> bool {
        let key = key & KEY_MASK;
        let mut dib = 1;
        let mut i = (key & (self.nbuckets as u64 - 1)) as usize;
        while self.buckets[i] != 0 {
            if Self::key(self.buckets[i]) == key {
                return true;
            }
            if Self::dib(self.buckets[i]) < dib {
                let tmp = self.buckets[i];
                self.buckets[i] = Self::set_key_dib(key, dib);
                let key = Self::key(tmp);
                dib = Self::dib(tmp);
                i = (i + 1) & (self.nbuckets - 1);
                continue;
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
        self.buckets[i] = Self::set_key_dib(key, dib);
        self.count += 1;
        true
    }

    pub fn test(&self, key: u64) -> bool {
        let key = Self::mix(key);
        if !self.bits.is_empty() {
            return self.testadd(key, false);
        }
        if self.buckets.is_empty() {
            return false;
        }
        let key = key & KEY_MASK;
        let mut dib = 1;
        let mut i = (key & (self.nbuckets as u64 - 1)) as usize;
        while self.buckets[i] != 0 {
            if Self::key(self.buckets[i]) == key {
                return true;
            }
            if Self::dib(self.buckets[i]) < dib {
                return false;
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
        false
    }

    // Helper functions for key and dib manipulation
    fn key(bucket: u64) -> u64 {
        bucket & KEY_MASK
    }

    fn dib(bucket: u64) -> u64 {
        bucket >> DIB_SHIFT
    }

    fn set_key_dib(key: u64, dib: u64) -> u64 {
        (key & KEY_MASK) | (dib << DIB_SHIFT)
    }
}
```