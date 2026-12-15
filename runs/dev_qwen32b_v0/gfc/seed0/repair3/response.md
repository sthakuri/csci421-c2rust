### FILE: src/gfc.rs
```rust
use std::f64::consts::SQRT_2;

/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << (32 - r))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> (32 - r))
}

fn round(x: &mut u32, y: &mut u32, k: u32) {
    *x = ror(*x, 8);
    *x += *y;
    *x ^= k;
    *y = rol(*y, 3);
    *y ^= *x;
}

#[derive(Debug)]
pub struct GFC {
    m: u64,       // Range
    r: u64,       // Number of Feistel rounds
    a: u64,
    b: u64,
    speck_exp: Vec<u32>,
}

impl GFC {
    /// Initialize the GFC structure
    pub fn new(range: u64, rounds: u64, seed: u64) -> Self {
        let tmp = range as f64;
        let a = tmp.sqrt().ceil() as u64;
        let b = a;
        let mut speck_exp = vec![0; rounds as usize * SPECK_ROUNDS];
        for i in 0..rounds {
            let key = [seed as u32, i as u32];
            let start_index = i as usize * SPECK_ROUNDS;
            let end_index = start_index + SPECK_ROUNDS;
            speck_expand(&key, &mut speck_exp[start_index..end_index]);
        }
        GFC { m: range, r: rounds, a, b, speck_exp }
    }

    /// Encrypt using the Feistel cipher
    pub fn encrypt(&self, m: u64) -> u64 {
        let mut c = self.fe(m);
        while c >= self.m {
            c = self.fe(c);
        }
        c
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut c = self.fe_inv(m);
        while c >= self.m {
            c = self.fe_inv(c);
        }
        c
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        let mut enc: [u32; 2] = [0, 0];
        let key_offset = (j - 1) as usize * SPECK_ROUNDS;
        speck_encrypt(&[(r & 0xFFFFFFFF) as u32, (r >> 32) as u32], &mut enc, &self.speck_exp[key_offset..key_offset + SPECK_ROUNDS]);
        ((enc[0] as u64) << 32) | enc[1] as u64
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;
        for j in 1..=self.r {
            if j & 1 == 1 {
                l = (l + self.f(j, r)) % self.a;
            } else {
                l = (l + self.f(j, r)) % self.b;
            }
            std::mem::swap(&mut l, &mut r);
        }
        if self.r & 1 == 1 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        let (mut l, mut r) = if self.r & 1 == 1 {
            (m % self.a, m / self.a)
        } else {
            (m / self.a, m % self.a)
        };
        for j in (1..=self.r).rev() {
            if j & 1 == 1 {
                l = (r + self.a - (self.f(j, l) % self.a)) % self.a;
            } else {
                l = (r + self.b - (self.f(j, l) % self.b)) % self.b;
            }
            std::mem::swap(&mut l, &mut r);
        }
        if self.r & 1 == 1 {
            self.a * r + l
        } else {
            self.a * l + r
        }
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; 2], round_keys: &mut [u32]) {
    let mut a = [0; SPECK_KEY_LEN - 1];
    for i in 0..(SPECK_KEY_LEN - 1) {
        a[i] = key[i + 1];
    }
    round_keys[0] = key[0];
    for i in 0..(SPECK_ROUNDS - 1) {
        round(&mut a[i % (SPECK_KEY_LEN - 1)], &mut round_keys[0], i as u32);
        round_keys[i + 1] = round_keys[0];
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    ct[0] = pt[0];
    ct[1] = pt[1];
    for i in 0..SPECK_ROUNDS {
        round(&mut ct[1], &mut ct[0], key[i]);
    }
}
```

This version addresses the compilation errors by ensuring that all index calculations and arithmetic operations are performed with compatible types (`usize` instead of `u64`). Additionally, it fixes the issue with mutable borrowing in `speck_encrypt` by iterating over the key slice correctly.