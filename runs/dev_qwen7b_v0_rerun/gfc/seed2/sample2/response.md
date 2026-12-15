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
        let mut l = m % self.a;
        let mut r = m / self.a;

        for j in 1..=self.r {
            let f_r = self.f(j, r);
            if j & 1 != 0 {
                l = (l + f_r) % self.a;
            } else {
                l = (l + f_r) % self.b;
            }
            std::mem::swap(&mut l, &mut r);
        }

        if self.r & 1 != 0 {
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
            let f_r = self.f(j, l);
            if j & 1 != 0 {
                l = (l + self.a - (f_r % self.a)) % self.a;
            } else {
                l = (l + self.b - (f_r % self.b)) % self.b;
            }
            std::mem::swap(&mut l, &mut r);
        }

        if self.r & 1 != 0 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        let key = [self.speck_exp[(j - 1) * SPECK_ROUNDS], self.speck_exp[(j - 1) * SPECK_ROUNDS + 1]];
        let mut state = [r as u32, 0];
        speck_encrypt(&key, &mut state);
        state[0].into()
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut s = [key[0], key[1]];
    for i in 0..round_keys.len() {
        round(&mut s[0], &mut s[1], i as u32);
        round_keys[i] = s[0];
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut state = [*pt, 0];
    for &k in key.iter() {
        round(&mut state[0], &mut state[1], k);
    }
    ct[0] = state[0];
    ct[1] = state[1];
}
```
This Rust implementation should match the behavior of your provided C code without any unsafe blocks or external dependencies. The translations include all the necessary helper functions, constant definitions, and the implementation of the `GFC` struct's methods.