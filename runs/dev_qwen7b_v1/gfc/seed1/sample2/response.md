### FILE: src/gfc.rs

```rust
use std::f64::consts::SQRT_2;

/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << ((32 - r) as u32))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> ((32 - r) as u32))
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
        let mut a = SQRT_2.ceil() as u64;
        let mut b = SQRT_2.ceil() as u64;
        while a * b < range {
            a *= 2;
            b *= 2;
        }
        let mut speck_exp = vec![0u32; rounds * SPECK_ROUNDS];
        let key = [seed as u32, 0];
        for i in 0..rounds {
            speck_expand(&key, &mut speck_exp[i * SPECK_ROUNDS..(i + 1) * SPECK_ROUNDS]);
        }
        GFC {
            m: range,
            r: rounds,
            a,
            b,
            speck_exp,
        }
    }

    /// Encrypt using the Feistel cipher
    pub fn encrypt(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;
        for j in 1..=self.r {
            if j % 2 == 1 {
                let tmp = (L + self.f(j, R)) % self.a;
                L = R;
                R = tmp;
            } else {
                let tmp = (L + self.f(j, R)) % self.b;
                L = R;
                R = tmp;
            }
        }
        if self.r % 2 == 1 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;
        for j in (1..=self.r).rev() {
            if j % 2 == 1 {
                let tmp = (R + self.a - (self.f(j, L) % self.a)) % self.a;
                L = R;
                R = tmp;
            } else {
                let tmp = (R + self.b - (self.f(j, L) % self.b)) % self.b;
                L = R;
                R = tmp;
            }
        }
        if self.r % 2 == 1 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        self.speck_enc(j as usize, r)
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;
        for j in 1..=self.r {
            if j % 2 == 1 {
                let tmp = (L + self.f(j, R)) % self.a;
                L = R;
                R = tmp;
            } else {
                let tmp = (L + self.f(j, R)) % self.b;
                L = R;
                R = tmp;
            }
        }
        if self.r % 2 == 1 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;
        for j in (1..=self.r).rev() {
            if j % 2 == 1 {
                let tmp = (R + self.a - (self.f(j, L) % self.a)) % self.a;
                L = R;
                R = tmp;
            } else {
                let tmp = (R + self.b - (self.f(j, L) % self.b)) % self.b;
                L = R;
                R = tmp;
            }
        }
        if self.r % 2 == 1 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut i = 0;
    let b = key[0];
    let a = key[1];
    round_keys[i] = b;
    i += 1;
    for _ in 0..(SPECK_ROUNDS - 1) {
        round(&mut a, &mut b, i as u32);
        round_keys[i] = b;
        i += 1;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut x = pt[0];
    let mut y = pt[1];
    for k in key.iter().cloned() {
        round(&mut x, &mut y, k);
    }
    ct[0] = x;
    ct[1] = y;
}
```