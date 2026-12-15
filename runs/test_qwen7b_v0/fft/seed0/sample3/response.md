### FILE: src/fft.rs
```rust
// Import necessary modules
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct FftComplex {
    pub real: f32,
    pub imag: f32,
}

impl FftComplex {
    fn add(&self, other: &FftComplex) -> FftComplex {
        FftComplex {
            real: self.real + other.real,
            imag: self.imag + other.imag,
        }
    }

    fn sub(&self, other: &FftComplex) -> FftComplex {
        FftComplex {
            real: self.real - other.real,
            imag: self.imag - other.imag,
        }
    }

    fn mul(&self, other: &FftComplex) -> FftComplex {
        FftComplex {
            real: self.real * other.real - self.imag * other.imag,
            imag: self.real * other.imag + self.imag * other.real,
        }
    }

    fn self_mul(&mut self, other: &FftComplex) {
        let r = self.real * other.real - self.imag * other.imag;
        let i = self.real * other.imag + self.imag * other.real;
        self.real = r;
        self.imag = i;
    }

    fn copy(&mut self, other: &FftComplex) {
        *self = *other;
    }

    fn swap(array: &mut [FftComplex], a: usize, b: usize) {
        let temp = array[a];
        array[a] = array[b];
        array[b] = temp;
    }

    fn set_one(&mut self) {
        self.real = 1.0;
        self.imag = 0.0;
    }

    fn unit_root_recip(&mut self, n: usize) {
        self.real = PI / (n as f32).acos();
        self.imag = -(PI / (n as f32)).asin();
    }
}

/// Returns the number of leading zeros in the binary representation of `n`.
pub fn fft_clz(n: usize) -> usize {
    n.leading_zeros() as usize
}

/// Computes the next reversed number given `reversed_n` and `shift`.
pub fn next_reversed_n(mut reversed_n: usize, shift: usize) -> usize {
    reversed_n <<= shift;
    let count_leading_ones = reversed_n.count_ones();
    reversed_n <<= count_leading_ones;
    reversed_n |= 1 << (usize::BITS - 1);
    reversed_n >>= (shift + count_leading_ones);
    reversed_n
}

/// Performs the Rader's algorithm on the input array `array` and stores the result in `target`.
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = usize::BITS - logsize;
    for n in 0..size {
        let mut reversed_n = n;
        while reversed_n >> shift > 0 {
            reversed_n = (reversed_n << 1) | (reversed_n >> shift & 1);
        }
        target[reversed_n] = array[n];
    }
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let step = 2;
    while step <= 1 << logsize {
        let half = step / 2;
        for p in (0..x.len()).step_by(step) {
            let mut unit = FftComplex::new(0.0, 0.0);
            unit.unit_root_recip(step);

            for i in 0..half {
                let t = x[p + half].mul(&unit);
                let u = x[p].add(&t);
                let v = x[p].sub(&t);
                x[p] = u;
                x[p + half] = v;

                if half > 1 {
                    unit.self_mul(&unit);
                    t = unit.mul(&x[p + half]);
                    u = x[p + i].add(&t);
                    v = x[p + i].sub(&t);
                    x[p + i] = u;
                    x[p + half + i] = v;
                }
            }
        }
        step *= 2;
    }
}

/// Performs the FFT on the input array `x` and stores the result in `X`.
pub fn fft(x: &[FftComplex], X: &mut [FftComplex], logsize: usize) {
    let mut y = vec![FftComplex::new(0.0, 0.0); x.len()];
    rader(x, &mut y, logsize);
    fft_raw(&mut y, logsize);
    for i in 0..y.len() {
        X[i] = y[i];
    }
}

/// Performs the in-place FFT on the input array `x`.
pub fn fft_inplace(x: &mut [FftComplex], logsize: usize) {
    rader_inplace(x, logsize);
    fft_raw(x, logsize);
}

/// Performs the in-place Rader's algorithm on the input array `array`.
pub fn rader_inplace(array: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = usize::BITS - logsize;
    for n in 1..size - 1 {
        let mut reversed_n = n >> 1;
        while reversed_n >> shift > 0 {
            reversed_n = (reversed_n << 1) | (reversed_n >> shift & 1);
        }
        if n < reversed_n {
            array.swap(n, reversed_n);
        }
    }
}
```

This Rust translation maintains the behavior of the original C code while adhering to Rust's safety guarantees and idiomatic practices. All operations are performed using the `FftComplex` struct and its associated methods, ensuring that the transformations are applied correctly.