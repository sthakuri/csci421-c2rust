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

        let tmp = (range as f64).sqrt().ceil() as u64;
        gfc.a = tmp;
        gfc.b = tmp;

        for i in 0..rounds {
            let key = [seed, i];
            let key_u32: [u32; 2] = key.map(|k| k as u32);
            speck_expand(&key_u32, &mut gfc.speck_exp[i * SPECK_ROUNDS..(i + 1) * SPECK_ROUNDS]);
        }

        gfc
    }

    /// Encrypt using the Feistel cipher
    pub fn encrypt(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;
        let mut tmp;

        for j in 1..=self.r {
            if j % 2 == 1 {
                tmp = (l + self.f(j, r)) % self.a;
            } else {
                tmp = (l + self.f(j, r)) % self.b;
            }
            l = r;
            r = tmp;
        }

        if self.r % 2 == 1 {
            self.a * l + r
        } else {
            self.a * r + l
        }
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut l = m % self.a;
        let mut r = m / self.a;
        let mut tmp;

        for j in (1..=self.r).rev() {
            if j % 2 == 1 {
                tmp = (r + self.a - (self.f(j, l) % self.a)) % self.a;
            } else {
                tmp = (r + self.b - (self.f(j, l) % self.b)) % self.b;
            }
            r = l;
            l = tmp;
        }

        if self.r % 2 == 1 {
            self.a * r + l
        } else {
            self.a * l + r
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        self.fe(j)
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, j: u64) -> u64 {
        let key = &self.speck_exp[(j - 1) * SPECK_ROUNDS..j * SPECK_ROUNDS];
        let key_u32: [u32; 2] = key.try_into().unwrap();
        let mut ct = [0u32; 2];
        speck_encrypt(&key_u32, &mut ct);
        (ct[0] as u64) << 32 | ct[1] as u64
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        let key = &self.speck_exp[(m as u64 - 1) * SPECK_ROUNDS..m as u64 * SPECK_ROUNDS];
        let key_u32: [u32; 2] = key.try_into().unwrap();
        let mut ct = [0u32; 2];
        speck_encrypt(&key_u32, &mut ct);
        (ct[0] as u64) << 32 | ct[1] as u64
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut i = 0;
    let mut b = key[0];
    let mut a: [u32; 3] = [key[1], key[2], key[3]];

    while i < (SPECK_KEY_LEN - 1) {
        a[i] = key[i + 1];
        i += 1;
    }

    round_keys[0] = b;

    while i < SPECK_ROUNDS {
        round(&mut a[i % (SPECK_KEY_LEN - 1)], &mut b, i as u32);
        round_keys[i + 1] = b;
        i += 1;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut s = pt.to_vec();

    for k in key.iter() {
        round(&mut s[1], &mut s[0], *k);
    }

    ct.copy_from_slice(&s);
}
```