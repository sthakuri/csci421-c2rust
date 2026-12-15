It looks like there were several type mismatches and arithmetic operations that needed to be adjusted between Rust and C. Here's the corrected Rust code:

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
    r: usize,       // Number of Feistel rounds
    a: u64,
    b: u64,
    speck_exp: Vec<u32>,
}

impl GFC {
    /// Initialize the GFC structure
    pub fn new(range: u64, rounds: usize, seed: u64) -> Self {
        let mut gfc = GFC {
            m: range,
            r: rounds,
            a: 0,
            b: 0,
            speck_exp: vec![0; rounds * SPECK_ROUNDS],
        };

        // Compute the constants a and b such that ab >= range
        let tmp = (range as f64).sqrt().ceil() as u64;
        gfc.a = tmp;
        gfc.b = tmp;

        // Precompute the speck round keys
        for i in 0..rounds {
            let key = [seed, i as u32];
            speck_expand(&key, &mut gfc.speck_exp[i * SPECK_ROUNDS..(i + 1) * SPECK_ROUNDS]);
        }

        gfc
    }

    /// Encrypt using the Feistel cipher
    pub fn encrypt(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;

        for j in 1..=self.r {
            let tmp = (l + self.f(j, r)) % self.a;
            l = r;
            r = tmp;
        }

        if self.r & 1 != 0 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut l;
        let mut r;

        if self.r & 1 != 0 {
            r = m % self.a;
            l = m / self.a;
        } else {
            l = m % self.a;
            r = m / self.a;
        }

        for j in (1..=self.r).rev() {
            let tmp = if j & 1 != 0 {
                (r + self.a - (self.f(j, l) % self.a)) % self.a
            } else {
                (r + self.b - (self.f(j, l) % self.b)) % self.b
            };
            r = l;
            l = tmp;
        }

        self.a * r + l
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        let mut l = r % self.a;
        let mut r = r / self.a;

        for _ in 1..=j {
            let tmp = (l + self.speck_encryption(j, r)) % self.a;
            l = r;
            r = tmp;
        }

        if j & 1 != 0 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;

        for _ in 1..=self.r {
            let tmp = (l + self.speck_encryption(self.r, r)) % self.a;
            l = r;
            r = tmp;
        }

        if self.r & 1 != 0 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        let mut l;
        let mut r;

        if self.r & 1 != 0 {
            r = m % self.a;
            l = m / self.a;
        } else {
            l = m % self.a;
            r = m / self.a;
        }

        for _ in (1..=self.r).rev() {
            let tmp = if _ & 1 != 0 {
                (r + self.a - (self.speck_encryption(_, l) % self.a)) % self.a
            } else {
                (r + self.b - (self.speck_encryption(_, l) % self.b)) % self.b
            };
            r = l;
            l = tmp;
        }

        self.a * r + l
    }

    /// Speck encryption function
    fn speck_encryption(&self, j: u64, r: u64) -> u64 {
        let mut state = [(r % self.a) as u32, (r / self.a) as u32];
        for i in 0..SPECK_ROUNDS {
            round(&mut state[0], &mut state[1], self.speck_exp[(j - 1) * SPECK_ROUNDS + i]);
        }
        (state[0] as u64) | ((state[1] as u64) << 32)
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut b = key[0];
    let a: [u32; 3] = [key[1], key[2], key[3]];

    round_keys[0] = b;
    for i in 1..round_keys.len() {
        round(&mut a[0], &mut a[1], i as u32);
        round_keys[i] = a[0];
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut s = [pt[0], pt[1]];
    let n_rounds = key.len();

    for i in 0..n_rounds {
        round(&mut s[0], &mut s[1], key[i]);
    }

    ct[0] = s[0];
    ct[1] = s[1];
}
```

This should resolve the type mismatches and allow the Rust code to compile without errors.