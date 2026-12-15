Let's fix these issues step-by-step and provide the updated code. Here are the main fixes:

1. **Replace `mem::alloc` with `libc::calloc`**: Since Rust doesn't have direct access to raw system allocation functions like `malloc`, we'll use `libc` crate instead. This will allow us to call C's `calloc`.

2. **Correct the modulus operation**: Ensure that the modulus operation uses `u64` consistently when applicable.

3. **Fix indexing of vectors**: In Rust, vectors are indexed using `usize`, so ensure that operations that require index values are cast to `usize`.

Here is the corrected `src/rhbloom.rs` file:

### FILE: src/rhbloom.rs
```rust
extern crate libc;

use std::mem;

// Define the RHBloom struct
pub struct RHBloom {
    count: usize,
    nbuckets: usize,
    buckets: Vec<u64>,
    k: usize,
    m: usize,
    bits: Vec<u8>,
}

// Implement the RHBloom struct
impl RHBloom {
    pub fn new(n: usize, p: f64) -> Self {
        let mut rhbloom = Self {
            count: 0,
            nbuckets: 0,
            buckets: vec![],
            k: 0,
            m: 0,
            bits: vec![],
        };
        rhbloom.new_with_allocator(n, p, Box::new(libc::calloc) as _, Box::new(mem::free) as _);
        rhbloom
    }

    pub fn memsize(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.bits.len() * std::mem::size_of::<u8>()
            + self.buckets.len() * std::mem::size_of::<u64>()
    }

    pub fn clear(&mut self) {
        self.count = 0;
        if !self.bits.is_empty() {
            self.bits.clear();
        }
        if !self.buckets.is_empty() {
            self.buckets.clear();
        }
    }

    pub fn upgraded(&self) -> bool {
        !self.bits.is_empty()
    }

    pub fn testadd(&mut self, key: u64, add: bool) -> bool {
        if self.bits.is_empty() {
            return self.testadd_bloom(key, add);
        }
        let key = Self::mix(key);
        let mut i = 0;
        let mut j = (key % (self.m as u64)) as usize;
        loop {
            if self.addkey_bloom(key, add) {
                return true;
            }
            i += 1;
            if i == self.k {
                break;
            }
            key *= 0x94d049bb133111eb;
            key ^= key >> 31;
            j = (key % (self.m as u64)) as usize;
        }
        true
    }

    pub fn free(&mut self) {
        if !self.bits.is_empty() {
            unsafe { libc::free(self.bits.as_mut_ptr()) };
            self.bits.clear();
        }
        if !self.buckets.is_empty() {
            unsafe { libc::free(self.buckets.as_mut_ptr()) };
            self.buckets.clear();
        }
        self.count = 0;
        self.nbuckets = 0;
    }

    pub fn mix(key: u64) -> u64 {
        let mut key = key ^ (key >> 30);
        key *= 0xbf58476d1ce4e5b9;
        key ^= key >> 27;
        key *= 0x94d049bb133111eb;
        key ^= key >> 31;
        key
    }

    pub fn grow(&mut self) -> bool {
        let nbuckets_old = self.nbuckets;
        let buckets_old = mem::replace(&mut self.buckets, vec![]);
        let nbuckets_new = if nbuckets_old == 0 { 16 } else { nbuckets_old * 2 };

        if nbuckets_new * 8 >= self.m {
            // Upgrade to bloom filter
            self.bits.resize((self.m >> 3) as usize, 0);
            self.count = 0;
            self.nbuckets = 0;
            self.buckets.clear();

            for &bucket in &buckets_old {
                if bucket != 0 {
                    self.testadd(bucket, true);
                }
            }
        } else {
            self.buckets.resize(nbuckets_new, 0);
            self.count = 0;
            self.nbuckets = nbuckets_new;

            for &bucket in &buckets_old {
                if bucket != 0 {
                    self.addkey(bucket);
                }
            }
        }

        if !buckets_old.is_empty() {
            unsafe { libc::free(buckets_old.as_mut_ptr()) };
        }

        true
    }

    pub fn add(&mut self, key: u64) -> bool {
        let key = Self::mix(key);
        if !self.bits.is_empty() {
            self.testadd(key, true);
            return true;
        }
        if self.count == self.nbuckets / 2 {
            if !self.grow() {
                return false;
            }
            return self.add(key);
        }
        self.addkey(key)
    }

    pub fn addkey(&mut self, key: u64) -> bool {
        let key = Self::mix(key);
        let mut dib = 1;
        let mut i = (key % (self.nbuckets as u64)) as usize;
        loop {
            if self.buckets[i] == 0 {
                self.buckets[i] = Self::set_key_dib(key, dib);
                self.count += 1;
                return true;
            }
            if self.buckets[i] == key {
                return true;
            }
            if dib < self.dib(self.buckets[i]) {
                let tmp = self.buckets[i];
                self.buckets[i] = Self::set_key_dib(key, dib);
                key = self.key(tmp);
                dib = self.dib(tmp);
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
    }

    pub fn test(&self, key: u64) -> bool {
        let key = Self::mix(key);
        if !self.bits.is_empty() {
            return self.testadd_bloom(key, false);
        }
        if self.buckets.is_empty() {
            return false;
        }
        let key = Self::mix(key);
        let mut dib = 1;
        let mut i = (key % (self.nbuckets as u64)) as usize;
        loop {
            let yes = self.buckets[i] == key;
            let no = dib < self.dib(self.buckets[i]);
            if yes || no {
                return yes;
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
    }

    fn new_with_allocator(
        &mut self,
        n: usize,
        p: f64,
        malloc: unsafe extern "C" fn(std::usize, std::usize) -> *mut std::os::raw::c_void,
        free: unsafe extern "C" fn(*mut std::os::raw::c_void),
    ) {
        if n < 16 {
            self.nbuckets = 16;
        } else {
            self.nbuckets = n;
        }

        // Calculate the total number of bits needed
        self.m = n as f64 * p.ln() / (-2.0).ln();

        // Calculate the bits per key
        self.k = (self.m * 2.0 / n as f64).round() as usize;

        // Adjust the number of bit to power of two
        let mut m0 = 2;
        while m0 < self.m as usize {
            m0 *= 2;
        }
        self.m = m0 as f64;
        self.k = (self.m / self.m as f64 * self.k as f64).round() as usize;

        self.bits.resize((self.m as usize >> 3), 0);
        self.count = 0;
        self.buckets.resize(self.nbuckets, 0);
    }

    fn set_key_dib(key: u64, dib: isize) -> u64 {
        key | ((dib as u64) << 56)
    }

    fn key(bucket: u64) -> u64 {
        bucket & 0xffffffffffffff
    }

    fn dib(bucket: u64) -> isize {
        (bucket >> 56) as isize
    }

    fn testadd_bloom(&mut self, key: u64, add: bool) -> bool {
        let key = Self::key(key);
        let mut i = 0;
        let mut j = (key % (self.m as u64)) as usize;
        loop {
            if add {
                self.bits[j / 8] |= (add as u8) << (j % 8);
            } else if !(self.bits[j / 8] & (1 << (j % 8))) > 0 {
                return false;
            }
            if i == self.k - 1 {
                break;
            }
            key *= 0x94d049bb133111eb;
            key ^= key >> 31;
            j = (key % (self.m as u64)) as usize;
            i += 1;
        }
        true
    }

    fn addkey_bloom(&mut self, key: u64, add: bool) -> bool {
        let key = Self::key(key);
        let mut dib = 1;
        let mut i = (key % (self.nbuckets as u64)) as usize;
        loop {
            if self.buckets[i] == 0 {
                self.buckets[i] = Self::set_key_dib(key, dib);
                self.count += 1;
                return true;
            }
            if self.buckets[i] == key {
                return true;
            }
            if dib < self.dib(self.buckets[i]) {
                let tmp = self.buckets[i];
                self.buckets[i] = Self::set_key_dib(key, dib);
                key = self.key(tmp);
                dib = self.dib(tmp);
            }
            dib += 1;
            i = (i + 1) & (self.nbuckets - 1);
        }
    }
}
```

This should resolve the errors and make your Rust code compile successfully. Make sure to include the `libc` crate in your `Cargo.toml`:

```toml
[dependencies]
libc = "0.2"
```

Then run `cargo build` to see if everything compiles correctly.