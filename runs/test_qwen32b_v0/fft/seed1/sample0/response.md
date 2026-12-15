### FILE: src/fft.rs
```rust
// Import necessary modules
use std::f32::consts::PI;

// Define the fft_complex struct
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
        self.real = other.real;
        self.imag = other.imag;
    }
    fn swap(array: &mut [FftComplex], a: usize, b: usize) {
        array.swap(a, b);
    }
    fn set_one(&mut self) {
        self.real = 1.0;
        self.imag = 0.0;
    }
    fn unit_root_recip(&mut self, n: usize) {
        self.real = (2.0 * PI / n as f32).cos();
        self.imag = -(2.0 * PI / n as f32).sin();
    }
}

// Function Declarations
/// Returns the number of leading zeros in the binary representation of `n`.
pub fn fft_clz(n: usize) -> usize {
    n.leading_zeros() as usize
}

/// Computes the next reversed number given `reversed_n` and `shift`.
pub fn next_reversed_n(reversed_n: usize, shift: usize) -> usize {
    let mut reversed_n = reversed_n << shift;
    let count_leading_ones = fft_clz(!reversed_n);
    reversed_n <<= count_leading_ones;  // remove leading ones
    reversed_n |= 1 << (usize::BITS - 1);
    reversed_n >> (shift + count_leading_ones)
}

/// Performs the Rader's algorithm on the input array `array` and stores the result in `target`.
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = usize::BITS as usize - logsize;
    for (n, reversed_n) in (0..size).zip(rader_indices(size, shift)) {
        target[reversed_n].copy(&array[n]);
    }
}

/// Generates indices for Rader's algorithm.
fn rader_indices(size: usize, shift: usize) -> impl Iterator<Item = usize> {
    let mut n = 0;
    let mut reversed_n = 0;
    std::iter::from_fn(move || {
        if n >= size {
            None
        } else {
            let current_reversed_n = reversed_n;
            reversed_n = next_reversed_n(reversed_n, shift);
            n += 1;
            Some(current_reversed_n)
        }
    })
}

/// Performs the in-place Rader's algorithm on the input array `array`.
pub fn rader_inplace(array: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = usize::BITS as usize - logsize;
    let mut indices = rader_indices(size, shift).skip(1).take(size - 2);
    let mut reversed_n = indices.next().unwrap();
    for n in 1..size - 1 {
        if n < reversed_n {
            FftComplex::swap(array, n, reversed_n);
        }
        reversed_n = indices.next().unwrap();
    }
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let size = 1 << logsize;
    let mut step = 2;
    while step <= size {
        let half = step / 2;
        let mut unit = FftComplex { real: 1.0, imag: 0.0 };
        let unit_step = FftComplex {
            real: (2.0 * PI / step as f32).cos(),
            imag: -(2.0 * PI / step as f32).sin(),
        };
        for start in 0..size {
            if start % step == 0 {
                for i in 0..half {
                    let j = start + i;
                    let k = j + half;
                    let t = x[k];
                    let u = x[j];
                    x[j] = u.add(&t);
                    x[k] = u.sub(&t);
                    if half > 1 {
                        unit.self_mul(&unit_step);
                        let t = unit.mul(&x[k]);
                        let u = x[j];
                        x[j] = u.add(&t);
                        x[k] = u.sub(&t);
                    }
                }
            }
        }
        step *= 2;
    }
}

/// Performs the Fast Fourier Transform on the input array `x` and stores the result in `X`.
pub fn fft(x: &[FftComplex], X: &mut [FftComplex], logsize: usize) {
    rader(x, X, logsize);
    fft_raw(X, logsize);
}

/// Performs the in-place FFT on the input array `x`.
pub fn fft_inplace(x: &mut [FftComplex], logsize: usize) {
    rader_inplace(x, logsize);
    fft_raw(x, logsize);
}
```

This Rust translation maintains the logic and behavior of the original C code while adhering to Rust's safety guarantees and idioms. The `FftComplex` struct and its methods implement the necessary operations for complex numbers, and the FFT functions (`fft`, `fft_inplace`, etc.) are implemented to perform the same transformations as in the C version.