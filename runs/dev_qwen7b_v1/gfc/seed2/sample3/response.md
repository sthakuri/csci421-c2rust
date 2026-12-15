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
        let mut gfc = GFC {
            m: range,
            r: rounds,
            a: 0,
            b: 0,
            speck_exp: vec![0; rounds * SPECK_ROUNDS],
        };

        let tmp = SQRT_2.fract().ceil() as u64;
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
        let (mut l, mut r) = (m % self.a, m / self.a);
        for j in 1..=self.r {
            let f = self.f(j, r);
            if j & 1 != 0 {
                l = r;
                r = (l + f) % self.a;
            } else {
                l = r;
                r = (l + f) % self.b;
            }
        }
        self.a * r + l
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let (mut l, mut r) = (m % self.a, m / self.a);
        for j in (1..=self.r).rev() {
            if j & 1 != 0 {
                let f = self.f_inv(j, l);
                r = l;
                l = (r - f + self.a) % self.a;
            } else {
                let f = self.f_inv(j, l);
                r = l;
                l = (r - f + self.b) % self.b;
            }
        }
        self.a * l + r
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        let key = [j, 0];
        let mut ct = [0, 0];
        speck_encrypt(&[(r as u32) << 16, (j as u32) << 16], &mut ct, &key);
        (ct[0] as u64) << 32 | (ct[1] as u64)
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        let (mut l, mut r) = (m % self.a, m / self.a);
        for j in 1..=self.r {
            let f = self.f(j, r);
            if j & 1 != 0 {
                l = r;
                r = (l + f) % self.a;
            } else {
                l = r;
                r = (l + f) % self.b;
            }
        }
        self.a * r + l
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        let (mut l, mut r) = (m % self.a, m / self.a);
        for j in (1..=self.r).rev() {
            if j & 1 != 0 {
                let f = self.f_inv(j, l);
                r = l;
                l = (r - f + self.a) % self.a;
            } else {
                let f = self.f_inv(j, l);
                r = l;
                l = (r - f + self.b) % self.b;
            }
        }
        self.a * l + r
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let (k0, k1, k2, k3) = (key[0], key[1], key[2], key[3]);
    let mut s = vec![k0; SPECK_ROUNDS];

    for i in 1..SPECK_ROUNDS {
        s[i] = s[i - 1];
        round(&mut s[i], &mut s[i], (i as u32) ^ k1);
        round(&mut s[i], &mut s[i], (i as u32) ^ k2);
        round(&mut s[i], &mut s[i], (i as u32) ^ k3);
    }

    round_keys.copy_from_slice(&s);
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut x = pt[0];
    let mut y = pt[1];
    for &k in key.iter() {
        round(&mut x, &mut y, k);
    }
    ct[0] = x;
    ct[1] = y;
}
```