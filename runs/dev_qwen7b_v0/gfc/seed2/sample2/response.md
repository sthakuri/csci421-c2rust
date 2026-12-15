### FILE: src/gfc.rs
```rust
use std::f64::consts::SQRT_2;
/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << ((32 - r)))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> ((32 - r)))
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
        let mut gfc = GFC {
            m: range,
            r: rounds,
            a: 0,
            b: 0,
            speck_exp: vec![0; rounds * SPECK_ROUNDS],
        };

        let tmp = SQRT_2.fract().sqrt().ceil() as u64;
        gfc.a = tmp;
        gfc.b = tmp;

        for i in 0..rounds {
            let key = [seed, i];
            speck_expand(&key, &mut gfc.speck_exp[i * SPECK_ROUNDS..(i + 1) * SPECK_ROUNDS]);
        }

        gfc
    }

    /// Encrypt using the Feistel cipher
    pub fn encrypt(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;

        for j in 1..=self.r {
            let result = self.f(j, R);
            if j & 1 == 1 {
                L = (L + result) % self.a;
            } else {
                L = (L + result) % self.b;
            }
            std::mem::swap(&mut L, &mut R);
        }

        if self.r & 1 == 1 {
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
            let result = self.f_inv(j, L);
            if j & 1 == 1 {
                R = (R + result) % self.a;
            } else {
                R = (R + result) % self.b;
            }
            std::mem::swap(&mut L, &mut R);
        }

        if self.r & 1 == 1 {
            self.a * R + L
        } else {
            self.a * L + R
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        let enc = speck_encrypt(&[r as u32, (j - 1) as u32], &[0; 2], &self.speck_exp[(j - 1) * SPECK_ROUNDS..j * SPECK_ROUNDS]);
        enc[0] as u64
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;

        for j in 1..=self.r {
            let result = self.f(j, R);
            if j & 1 == 1 {
                L = (L + result) % self.a;
            } else {
                L = (L + result) % self.b;
            }
            std::mem::swap(&mut L, &mut R);
        }

        if self.r & 1 == 1 {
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
            let result = self.f_inv(j, L);
            if j & 1 == 1 {
                R = (R + result) % self.a;
            } else {
                R = (R + result) % self.b;
            }
            std::mem::swap(&mut L, &mut R);
        }

        if self.r & 1 == 1 {
            self.a * R + L
        } else {
            self.a * L + R
        }
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut i = 0;
    let mut b = key[0];
    let a = &key[1..];

    round_keys[i] = b;
    i += 1;

    for _ in 0..SPECK_ROUNDS - 1 {
        round(&mut a[i % (SPECK_KEY_LEN - 1)], &mut b, i as u32);
        round_keys[i] = b;
        i += 1;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    ct[0] = pt[0];
    ct[1] = pt[1];

    for k in key.iter() {
        round(&mut ct[1], &mut ct[0], *k);
    }
}
```