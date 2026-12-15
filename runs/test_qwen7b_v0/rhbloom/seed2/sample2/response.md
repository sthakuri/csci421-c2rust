### FILE: src/rhbloom.rs

```rust
// Import necessary modules
use std::mem::{align_of, size_of};
use std::ptr::{copy_nonoverlapping, null_mut};

// Define the RHBloom struct
pub struct RHBloom {
    count: usize,
    nbuckets: usize,
    buckets: Vec<u64>,
    k: usize,
    m: usize,
    bits: Vec<u8>,
}

const RHBLOOM_DIB_SHIFT: usize = 56;
const RHBLOOM_KEY_MASK: u64 = 0xFFFFFFFFFFFFFF;

// Helper function to extract the key from a u64
fn rhbloom_key(value: u64) -> u64 {
    value & RHBLOOM_KEY_MASK
}

// Helper function to extract the DIB from a u64
fn rhbloom_dib(value: u64) -> i32 {
    (value >> RHBLOOM_DIB_SHIFT) as i32
}

// Helper function to set the key and DIB in a u64
fn rhbloom_setkeydib(key: u64, dib: i32) -> u64 {
    (key << RHBLOOM_DIB_SHIFT | dib as u64) & !0xFF00000000000000
}

// Implementation of the RHBloom struct
impl RHBloom {
    pub fn new(n: usize, p: f64) -> Self {
        let mut rhbloom = Self {
            count: 0,
            nbuckets: 0,
            buckets: Vec::new(),
            k: 0,
            m: 0,
            bits: Vec::new(),
        };
        rhbloom.init(n, p);
        rhbloom
    }

    fn init(&mut self, n: usize, p: f64) {
        if n < 16 {
            self.nbuckets = 16;
        } else {
            self.nbuckets = n;
        }

        // Calculate the total number of bits needed
        self.m = ((n as f64 * p.ln()) / (-2_f64.ln() * (2_f64.ln() / n as f64).ln())).round() as usize;

        // Calculate the bits per key
        self.k = ((self.m as f64 / self.nbuckets as f64) * 2_f64.ln()).round() as usize;

        // Adjust the number of bits to power of two
        let mut m0 = 2;
        while m0 < self.m {
            m0 <<= 1;
        }
        self.k = ((self.m as f64 / m0 as f64) * self.k as f64).round() as usize;
        self.m = m0;

        self.bits.resize(self.m >> 3, 0);
        self.buckets.resize(self.nbuckets, 0);
    }

    pub fn memsize(&self) -> usize {
        size_of::<Self>() + self.m >> 3 + self.nbuckets * size_of::<u64>()
    }

    pub fn clear(&mut self) {
        self.count = 0;
        self.bits.fill(0);
        self.buckets.fill(0);
    }

    pub fn upgraded(&self) -> bool {
        !self.bits.is_empty()
    }

    pub fn testadd(&mut self, key: u64, add: bool) -> bool {
        let key = rhbloom_key(key);
        let mut i = 0;
        let mut j = key & (self.m - 1);
        loop {
            if add {
                self.bits[j >> 3] |= 1 << (j & 7);
            } else if !(self.bits[j >> 3] & 1 << (j & 7)) != 0 {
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
        self.k = 0;
        self.m = 0;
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
            self.add_all_from_buckets(&buckets_old);
        } else {
            self.buckets.resize(nbuckets_new, 0);
            self.count = 0;
            self.nbuckets = nbuckets_new;
            self.add_all_from_buckets(&buckets_old);
        }

        if !buckets_old.is_empty() {
            drop(buckets_old);
        }

        true
    }

    fn add_all_from_buckets(&mut self, buckets: &[u64]) {
        for &bucket in buckets.iter() {
            if rhbloom_dib(bucket) > 0 {
                self.addkey(rhbloom_key(bucket));
            }
        }
    }

    pub fn add(&mut self, key: u64) -> bool {
        let key = Self::mix(key);
        if self.bits.is_empty() {
            if !self.testadd(key, true) {
                return false;
            }
        } else if self.count == self.nbuckets >> 1 {
            if !self.grow() {
                return false;
            }
            continue;
        }
        self.addkey(key)
    }

    pub fn addkey(&mut self, key: u64) -> bool {
        let key = rhbloom_key(key);
        let mut dib = 1;
        let mut i = key & (self.nbuckets - 1);
        loop {
            if rhbloom_dib(self.buckets[i]) == 0 {
                self.buckets[i] = rhbloom_setkeydib(key, dib);
                self.count += 1;
                return true;
            } else if rhbloom_key(self.buckets[i]) == key {
                return true;
            } else if rhbloom_dib(self.buckets[i]) < dib {
                let tmp = self.buckets[i];
                self.buckets[i] = rhbloom_setkeydib(key, dib);
                key = rhbloom_key(tmp);
                dib = rhbloom_dib(tmp);
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
    }

    pub fn test(&self, key: u64) -> bool {
        let key = Self::mix(key);
        if !self.bits.is_empty() {
            return self.testadd(key, false);
        } else if self.buckets.is_empty() {
            return false;
        }
        let key = rhbloom_key(key);
        let mut dib = 1;
        let mut i = key & (self.nbuckets - 1);
        loop {
            let yes = rhbloom_key(self.buckets[i]) == key;
            let no = rhbloom_dib(self.buckets[i]) < dib;
            if yes || no {
                return yes;
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
    }
}
```