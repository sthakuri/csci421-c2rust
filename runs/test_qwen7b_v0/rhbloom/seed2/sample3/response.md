### FILE: src/rhbloom.rs

```rust
// Import necessary modules
use std::mem::{self, size_of};

const RHBLOOM_KEY_MASK: u64 = 0xFFFFFFFFFFFFFF00;
const RHBLOOM_DIB_SHIFT: u64 = 56;
const RHBLOOM_DIB_MASK: u64 = 0xFF;

#[derive(Debug)]
struct RHEntry {
    key_dib: u64,
}

impl RHEntry {
    fn new(key: u64, dib: usize) -> Self {
        RHEntry {
            key_dib: (key & RHBLOOM_KEY_MASK) | ((dib as u64) << RHBLOOM_DIB_SHIFT),
        }
    }

    fn key(&self) -> u64 {
        self.key_dib & RHBLOOM_KEY_MASK
    }

    fn dib(&self) -> usize {
        (self.key_dib >> RHBLOOM_DIB_SHIFT) as usize
    }

    fn set_key_dib(&mut self, key: u64, dib: usize) {
        self.key_dib = (key & RHBLOOM_KEY_MASK) | ((dib as u64) << RHBLOOM_DIB_SHIFT);
    }
}

pub struct RHBloom {
    count: usize,
    nbuckets: usize,
    buckets: Vec<RHEntry>,
    k: usize,
    m: usize,
    bits: Vec<u8>,
}

impl RHBloom {
    pub fn new(n: usize, p: f64) -> Self {
        let n = if n < 16 { 16 } else { n };

        let m = ((n as f64) * (p.ln() / (-2f64.ln()).ln())).ceil() as usize;
        let k = ((m as f64 / n as f64) * 2f64.ln()).round() as usize;

        let m0 = 2usize.pow(m.trailing_zeros());
        let k0 = ((m as f64 / m0 as f64) * k as f64).round() as usize;

        RHBloom {
            count: 0,
            nbuckets: 0,
            buckets: Vec::with_capacity(m0),
            k,
            m,
            bits: vec![0u8; m0 >> 3],
        }
    }

    pub fn memsize(&self) -> usize {
        let mut size = size_of::<Self>();
        if !self.bits.is_empty() {
            size += self.m >> 3;
        } else if !self.buckets.is_empty() {
            size += self.nbuckets << 3;
        }
        size
    }

    pub fn clear(&mut self) {
        if !self.bits.is_empty() {
            self.bits.fill(0);
        } else if !self.buckets.is_empty() {
            self.buckets.fill(RHEntry::new(0, 0));
            self.count = 0;
        }
    }

    pub fn upgraded(&self) -> bool {
        !self.bits.is_empty()
    }

    fn testadd(&mut self, key: u64, add: bool) -> bool {
        let key = key & RHBLOOM_KEY_MASK;
        let mut j = key as usize & (self.m - 1);
        let mut i = 0;

        loop {
            if add {
                self.bits[j >> 3] |= (1 << (j & 7)) as u8;
            } else if ((self.bits[j >> 3] >> (j & 7)) & 1) != 1 {
                return false;
            }
            if i == self.k - 1 {
                break;
            }
            key *= 0x94d049bb133111eb;
            key ^= key >> 31;
            j = key as usize & (self.m - 1);
            i += 1;
        }

        true
    }

    fn grow(&mut self) -> bool {
        let old_buckets = mem::take(&mut self.buckets);
        let old_nbuckets = self.nbuckets;
        let old_bits = mem::take(&mut self.bits);
        let old_count = self.count;

        self.nbuckets = if old_nbuckets == 0 { 16 } else { old_nbuckets * 2 };
        if self.nbuckets * 8 >= self.m >> 3 {
            // Upgrade to bloom filter
            self.bits.resize(self.m >> 3, 0);
            for entry in old_buckets.iter().filter(|entry| entry.dib() > 0) {
                self.testadd(entry.key(), true);
            }
        } else {
            self.buckets.resize(self.nbuckets << 3, RHEntry::new(0, 0));
            for entry in old_buckets.iter().filter(|entry| entry.dib() > 0) {
                self.addkey(entry.key());
            }
        }

        self.count = old_count;
        true
    }

    pub fn add(&mut self, key: u64) -> bool {
        let key = self.mix(key);
        if !self.bits.is_empty() {
            self.testadd(key, true);
            return true;
        }
        if self.count == self.nbuckets >> 1 {
            if !self.grow() {
                return false;
            }
        }
        self.addkey(key)
    }

    pub fn addkey(&mut self, key: u64) -> bool {
        let key = key & RHBLOOM_KEY_MASK;
        let mut dib = 1;
        let mut i = key as usize & (self.nbuckets - 1);

        loop {
            if self.buckets[i].dib() == 0 {
                self.buckets[i].set_key_dib(key, dib);
                self.count += 1;
                return true;
            }
            if self.buckets[i].key() == key {
                return true;
            }
            if self.buckets[i].dib() < dib {
                let tmp = self.buckets[i];
                self.buckets[i].set_key_dib(key, dib);
                key = tmp.key();
                dib = tmp.dib();
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
    }

    pub fn test(&self, key: u64) -> bool {
        let key = self.mix(key);
        if !self.bits.is_empty() {
            return self.testadd(key, false);
        }
        if self.buckets.is_empty() {
            return false;
        }
        let key = key & RHBLOOM_KEY_MASK;
        let mut dib = 1;
        let mut i = key as usize & (self.nbuckets - 1);

        loop {
            let yes = self.buckets[i].key() == key;
            let no = self.buckets[i].dib() < dib;
            if yes || no {
                return yes;
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
    }
}
```