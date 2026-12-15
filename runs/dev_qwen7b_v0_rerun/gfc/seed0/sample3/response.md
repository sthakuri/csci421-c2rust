### FILE: src/gfc.rs
```rust
use std::f64::consts::SQRT_2;
/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << ((32 - r) % 32))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> ((32 - r) % 32))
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
            let key = [seed as u32, i as u32];
            speck_expand(&key, &mut gfc.speck_exp[i * SPECK_ROUNDS..(i + 1) * SPECK_ROUNDS]);
        }

        gfc
    }

    /// Encrypt using the Feistel cipher
    pub fn encrypt(&self, m: u64) -> u64 {
        self.fe(m)
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        self.fe_inv(m)
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        F(&self, j, r)
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        fe(self, m)
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        fe_inv(self, m)
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut b = key[0];
    let a = &key[1..];

    round_keys[0] = b;
    for i in 0..(SPECK_ROUNDS - 1) {
        round(&mut a[i % (SPECK_KEY_LEN - 1)], &mut b, i as u32);
        round_keys[i + 1] = b;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut ct_local = [pt[0], pt[1]];

    for &k in key.iter() {
        round(&mut ct_local[1], &mut ct_local[0], k);
    }

    ct.copy_from_slice(&ct_local);
}

/// Random function F_j(R) in the paper
fn F(gfc: &GFC, j: u64, R: u64) -> u64 {
    let enc: u64;
    let key = &gfc.speck_exp[(j - 1) * SPECK_ROUNDS..j * SPECK_ROUNDS];
    let input: [u32; 2] = [(R >> 32) as u32, R as u32];
    let output: [u32; 2] = [0, 0];
    speck_encrypt(&input, &mut output, key);
    enc = ((output[0] as u64) << 32) | output[1] as u64;
    enc
}

/// Function fe[r, a, b]_K(m) in the paper
fn fe(gfc: &GFC, m: u64) -> u64 {
    let mut L = m % gfc.a;
    let mut R = m / gfc.a;

    for j in 1..=gfc.r {
        let tmp = if j & 1 == 1 {
            (L + F(gfc, j, R)) % gfc.a
        } else {
            (L + F(gfc, j, R)) % gfc.b
        };
        L = R;
        R = tmp;
    }

    if gfc.r & 1 == 1 {
        gfc.a * L + R
    } else {
        gfc.a * R + L
    }
}

/// Function fe^-1[r, a, b]_K(m) in the paper
fn fe_inv(gfc: &GFC, m: u64) -> u64 {
    let mut L = if gfc.r & 1 == 1 {
        m % gfc.a
    } else {
        m / gfc.a
    };
    let mut R = if gfc.r & 1 == 1 {
        m / gfc.a
    } else {
        m % gfc.a
    };

    for j in (1..=gfc.r).rev() {
        let tmp = if j & 1 == 1 {
            let f_value = F(gfc, j, L);
            let adjusted_f = if f_value == 0 { gfc.a } else { f_value };
            (R + gfc.a - adjusted_f) % gfc.a
        } else {
            let f_value = F(gfc, j, L);
            let adjusted_f = if f_value == 0 { gfc.b } else { f_value };
            (R + gfc.b - adjusted_f) % gfc.b
        };
        R = L;
        L = tmp;
    }

    if gfc.r & 1 == 1 {
        gfc.a * R + L
    } else {
        gfc.a * L + R
    }
}
```