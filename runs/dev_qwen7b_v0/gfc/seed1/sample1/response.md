### FILE: src/gfc.rs
```rust
use std::f64::consts::SQRT_2;

/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << ((std::mem::size_of::<u32>() * 8) - r))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> ((std::mem::size_of::<u32>() * 8) - r))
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
        let mut speck_exp = vec![0u32; rounds * SPECK_ROUNDS];
        let mut key = [seed as u32, 0];
        for i in 0..rounds {
            key[1] = i as u32;
            speck_expand(&key, &mut speck_exp[i * SPECK_ROUNDS..(i + 1) * SPECK_ROUNDS]);
        }
        let tmp = SQRT_2.ceil() as u64;
        Self {
            m: range,
            r: rounds,
            a: tmp,
            b: tmp,
            speck_exp,
        }
    }

    /// Encrypt using the Feistel cipher
    pub fn encrypt(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;
        for j in 1..=self.r {
            let tmp = if j & 1 == 1 {
                (l + self.f(j, r)) % self.a
            } else {
                (l + self.f(j, r)) % self.b
            };
            l = r;
            r = tmp;
        }
        if self.r & 1 == 1 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;
        for j in (1..=self.r).rev() {
            let tmp = if j & 1 == 1 {
                (r + self.a - (self.f(j, l) % self.a)) % self.a
            } else {
                (r + self.b - (self.f(j, l) % self.b)) % self.b
            };
            l = r;
            r = tmp;
        }
        if self.r & 1 == 1 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        let enc = self.speck_enc(j, r);
        enc
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;
        for j in 1..=self.r {
            let tmp = if j & 1 == 1 {
                (l + self.f(j, r)) % self.a
            } else {
                (l + self.f(j, r)) % self.b
            };
            l = r;
            r = tmp;
        }
        if self.r & 1 == 1 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;
        for j in (1..=self.r).rev() {
            let tmp = if j & 1 == 1 {
                (r + self.a - (self.f(j, l) % self.a)) % self.a
            } else {
                (r + self.b - (self.f(j, l) % self.b)) % self.b
            };
            l = r;
            r = tmp;
        }
        if self.r & 1 == 1 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    fn speck_enc(&self, j: u64, r: u64) -> u64 {
        let key = &self.speck_exp[(j - 1) * SPECK_ROUNDS..j * SPECK_ROUNDS];
        let mut state = [(r as u32), (l as u32)];
        speck_encrypt(&state, &mut state, key);
        (state[0] as u64) | ((state[1] as u64) << 32)
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut b = key[0];
    let a: [u32; SPECK_KEY_LEN - 1] = [key[i] for i in 1..SPECK_KEY_LEN];
    round_keys[0] = b;
    for i in 0..(SPECK_ROUNDS - 1) {
        round(&mut a[i % (SPECK_KEY_LEN - 1)], &mut b, i as u32);
        round_keys[i + 1] = b;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    ct.copy_from_slice(pt);
    for k in key.iter().cloned() {
        round(&mut ct[1], &mut ct[0], k);
    }
}
```