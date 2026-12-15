### FILE: src/rhbloom.rs
```rust
// Import necessary modules
use std::cmp;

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
const KEY_MASK: u64 = 0xFFFFFFFFFFFFFF;
const DIB_SHIFT: u64 = 56;

// Macros for key and dib extraction
macro_rules! rhbloom_key {
    ($x: expr) => { $x & KEY_MASK };
}

macro_rules! rhbloom_dib {
    ($x: expr) => { ($x >> DIB_SHIFT) as i32 };
}

macro_rules! rhbloom_set_key_dib {
    ($key: expr, $dib: expr) => { ($key & KEY_MASK) | (($dib as u64) << DIB_SHIFT) };
}

// Implement the RHBloom struct
impl RHBloom {
    pub fn new(n: usize, p: f64) -> Self {
        let mut n = n;
        if n < 16 {
            n = 16;
        }

        // Calculate the total number of bits needed
        let m = (n as f64 * p.ln() / (-(2.0_f64.ln()).powi(2))).ceil() as usize;

        // Calculate the bits per key
        let k = ((m as f64 / n as f64) * 2.0_f64.ln()).round() as usize;

        // Adjust the number of bits to power of two
        let mut m0 = 2;
        while m0 < m {
            m0 *= 2;
        }
        let k0 = ((m as f64 / m0 as f64) * k as f64).round() as usize;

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
        let mut size = std::mem::size_of::<Self>();
        size += if !self.bits.is_empty() {
            self.m >> 3
        } else {
            self.nbuckets << 3
        };
        size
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
        let key = rhbloom_key!(key);
        let mut i = 0;
        let mut j = key & (self.m - 1);

        while i < self.k {
            let bit_index = j >> 3;
            let bit_offset = j & 7;
            if add {
                self.bits[bit_index] |= 1 << bit_offset;
            } else if self.bits[bit_index] & (1 << bit_offset) == 0 {
                return false;
            }
            if i == self.k - 1 {
                break;
            }
            key *= 0x94d049bb133111eb;
            key ^= key >> 31;
            j = key & (self.m - 1);
            i += 1;
        }

        true
    }

    pub fn free(&mut self) {
        self.bits.clear();
        self.buckets.clear();
        self.count = 0;
        self.nbuckets = 0;
    }

    pub fn mix(key: u64) -> u64 {
        let mut key = key;
        key ^= key >> 30;
        key *= 0xbf58476d1ce4e5b9;
        key ^= key >> 27;
        key *= 0x94d049bb133111eb;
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
            self.buckets.clear();
            for &bucket in &buckets_old {
                if rhbloom_dib!(bucket) > 0 {
                    self.testadd(bucket, true);
                }
            }
        } else {
            self.buckets.resize(nbuckets_new, 0);
            self.count = 0;
            self.nbuckets = nbuckets_new;
            for &bucket in &buckets_old {
                if rhbloom_dib!(bucket) > 0 {
                    self.addkey(bucket);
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
        let key = rhbloom_key!(key);
        let mut dib = 1;
        let mut i = key & (self.nbuckets - 1);

        while dib <= 64 {
            let current_key = rhbloom_key!(self.buckets[i]);
            let current_dib = rhbloom_dib!(self.buckets[i]);

            if current_dib == 0 {
                self.buckets[i] = rhbloom_set_key_dib!(key, dib);
                self.count += 1;
                return true;
            }
            if current_key == key {
                return true;
            }
            if current_dib < dib {
                let tmp = self.buckets[i];
                self.buckets[i] = rhbloom_set_key_dib!(key, dib);
                key = current_key;
                dib = current_dib;
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }

        false
    }

    pub fn test(&self, key: u64) -> bool {
        let key = Self::mix(key);
        if !self.bits.is_empty() {
            return self.testadd(key, false);
        }
        if self.buckets.is_empty() {
            return false;
        }
        let key = rhbloom_key!(key);
        let mut dib = 1;
        let mut i = key & (self.nbuckets - 1);

        while dib <= 64 {
            let current_key = rhbloom_key!(self.buckets[i]);
            let current_dib = rhbloom_dib!(self.buckets[i]);

            if current_key == key {
                return true;
            }
            if current_dib < dib {
                return false;
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }

        false
    }
}
```