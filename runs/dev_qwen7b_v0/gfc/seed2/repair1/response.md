### FILE: src/gfc.rs
```rust
use std::f64::consts::SQRT_2;

/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << ((std::mem::size_of::<u32>() * 8) as u32 - r))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> ((std::mem::size_of::<u32>() * 8) as u32 - r))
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

        let tmp = (gfc.m as f64).sqrt().ceil() as u64;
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
        let mut tmp;

        for j in 1..=self.r {
            if j % 2 != 0 {
                tmp = (L + self.f(j, R)) % self.a;
            } else {
                tmp = (L + self.f(j, R)) % self.b;
            }
            L = R;
            R = tmp;
        }

        if self.r % 2 != 0 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;
        let mut tmp;

        for j in (1..=self.r).rev() {
            if j % 2 != 0 {
                // Prevent underflows
                tmp = (R + self.a - (self.f(j, L) % self.a)) % self.a;
            } else {
                // Prevent underflows
                tmp = (R + self.b - (self.f(j, L) % self.b)) % self.b;
            }
            R = L;
            L = tmp;
        }

        if self.r % 2 != 0 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        self.fspeck(j, r)
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        self.encrypt(m)
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        self.decrypt(m)
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut S = vec![0; SPECK_ROUNDS];
    let b = key[0];
    let a = key[1..].to_vec();

    S[0] = b;
    for i in 0..SPECK_ROUNDS - 1 {
        round(&mut a[(i % a.len())], &mut S[i], i as u32);
        S[i + 1] = b;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut S = vec![0; SPECK_ROUNDS];
    speck_expand(key, &mut S);

    ct[0] = pt[0];
    ct[1] = pt[1];

    for i in 0..SPECK_ROUNDS {
        round(&mut ct[1], &mut ct[0], S[i]);
    }
}
```

### FILE: src/gfc.rs
```rust
use std::f64::consts::SQRT_2;

/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << ((std::mem::size_of::<u32>() * 8) as u32 - r))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> ((std::mem::size_of::<u32>() * 8) as u32 - r))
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

        let tmp = (gfc.m as f64).sqrt().ceil() as u64;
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
        let mut tmp;

        for j in 1..=self.r {
            if j % 2 != 0 {
                tmp = (L + self.f(j, R)) % self.a;
            } else {
                tmp = (L + self.f(j, R)) % self.b;
            }
            L = R;
            R = tmp;
        }

        if self.r % 2 != 0 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;
        let mut tmp;

        for j in (1..=self.r).rev() {
            if j % 2 != 0 {
                // Prevent underflows
                tmp = (R + self.a - (self.f(j, L) % self.a)) % self.a;
            } else {
                // Prevent underflows
                tmp = (R + self.b - (self.f(j, L) % self.b)) % self.b;
            }
            R = L;
            L = tmp;
        }

        if self.r % 2 != 0 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        self.fspeck(j, r)
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        self.encrypt(m)
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        self.decrypt(m)
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut S = vec![0; SPECK_ROUNDS];
    let b = key[0];
    let a = key[1..].to_vec();

    S[0] = b;
    for i in 0..SPECK_ROUNDS - 1 {
        round(&mut a[(i % a.len())], &mut S[i], i as u32);
        S[i + 1] = b;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut S = vec![0; SPECK_ROUNDS];
    speck_expand(key, &mut S);

    ct[0] = pt[0];
    ct[1] = pt[1];

    for i in 0..SPECK_ROUNDS {
        round(&mut ct[1], &mut ct[0], S[i]);
    }
}
```

### FILE: src/gfc.rs
```rust
use std::f64::consts::SQRT_2;

/// Constants for Speck encryption
const SPECK_ROUNDS: usize = 27;
const SPECK_KEY_LEN: usize = 4;

fn ror(x: u32, r: u32) -> u32 {
    (x >> r) | (x << ((std::mem::size_of::<u32>() * 8) as u32 - r))
}

fn rol(x: u32, r: u32) -> u32 {
    (x << r) | (x >> ((std::mem::size_of::<u32>() * 8) as u32 - r))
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

        let tmp = (gfc.m as f64).sqrt().ceil() as u64;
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
        let mut tmp;

        for j in 1..=self.r {
            if j % 2 != 0 {
                tmp = (L + self.f(j, R)) % self.a;
            } else {
                tmp = (L + self.f(j, R)) % self.b;
            }
            L = R;
            R = tmp;
        }

        if self.r % 2 != 0 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Decrypt using the Feistel cipher
    pub fn decrypt(&self, m: u64) -> u64 {
        let mut L = m % self.a;
        let mut R = m / self.a;
        let mut tmp;

        for j in (1..=self.r).rev() {
            if j % 2 != 0 {
                // Prevent underflows
                tmp = (R + self.a - (self.f(j, L) % self.a)) % self.a;
            } else {
                // Prevent underflows
                tmp = (R + self.b - (self.f(j, L) % self.b)) % self.b;
            }
            R = L;
            L = tmp;
        }

        if self.r % 2 != 0 {
            self.a * L + R
        } else {
            self.a * R + L
        }
    }

    /// Function F for Feistel cipher using Speck encryption
    fn f(&self, j: u64, r: u64) -> u64 {
        self.fspeck(j, r)
    }

    /// Function fe[r, a, b] for encryption
    fn fe(&self, m: u64) -> u64 {
        self.encrypt(m)
    }

    /// Function fe^-1[r, a, b] for decryption
    fn fe_inv(&self, m: u64) -> u64 {
        self.decrypt(m)
    }
}

/// Speck key expansion
fn speck_expand(key: &[u32; SPECK_KEY_LEN], round_keys: &mut [u32]) {
    let mut S = vec![0; SPECK_ROUNDS];
    let b = key[0];
    let a = key[1..].to_vec();

    S[0] = b;
    for i in 0..SPECK_ROUNDS - 1 {
        round(&mut a[(i % a.len())], &mut S[i], i as u32);
        S[i + 1] = b;
    }
}

/// Speck encryption function
fn speck_encrypt(pt: &[u32; 2], ct: &mut [u32; 2], key: &[u32]) {
    let mut S = vec![0; SPECK_ROUNDS];
    speck_expand(key, &mut S);

    ct[0] = pt[0];
    ct[1] = pt[1];

    for i in 0..SPECK_ROUNDS {
        round(&mut ct[1], &mut ct[0], S[i]);
    }
}
```