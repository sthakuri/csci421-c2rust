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
        let angle = -2.0 * PI / n as f32;
        self.real = angle.cos();
        self.imag = angle.sin();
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
    reversed_n <<= count_leading_ones; // remove leading ones
    reversed_n |= 1 << (usize::BITS - 1);
    reversed_n >> (shift + count_leading_ones)
}

/// Performs the Fast Fourier Transform on the input array `x` and stores the result in `X`.
pub fn fft(x: &[FftComplex], X: &mut [FftComplex], logsize: usize) {
    rader(x, X, logsize);
    fft_raw(X, logsize);
}

/// Performs the Rader's algorithm on the input array `array` and stores the result in `target`.
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = usize::BITS as usize - logsize;
    let mut reversed_n = 0;
    for n in 0..size {
        target[reversed_n].copy(&array[n]);
        reversed_n = next_reversed_n(reversed_n, shift);
    }
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let size = 1 << logsize;

    butterfly(x, 2);
    if logsize == 1 {
        return;
    }

    butterfly(x, 4);
    if logsize == 2 {
        return;
    }

    for step in (8..=size).step_by(8) {
        butterfly(x, step);
    }
}

fn butterfly(x: &mut [FftComplex], step: usize) {
    let half = step / 2;
    let mut unit = FftComplex { real: 0.0, imag: 0.0 };
    unit.unit_root_recip(step);

    for p in (0..x.len()).step_by(step) {
        let mut t = x[p + half];
        let mut u = x[p];
        x[p].copy(&u.add(&t));
        x[p + half].copy(&u.sub(&t));

        if half > 1 {
            let mut root = unit;
            for i in 1..half {
                let j = half + i;
                t.copy(&root.mul(&x[p + j]));
                u.copy(&x[p + i]);
                x[p + i].copy(&u.add(&t));
                x[p + j].copy(&u.sub(&t));
                root.self_mul(&unit);
            }
        }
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
    let shift = usize::BITS as usize - logsize;
    let mut reversed_n = size >> 1;
    for n in 1..size - 1 {
        if n < reversed_n {
            FftComplex::swap(array, n, reversed_n);
        }
        reversed_n = next_reversed_n(reversed_n, shift);
    }
}
```

This Rust code provides a translation of the given C FFT implementation, maintaining the interface as specified and adhering to the constraints of using only the Rust standard library without any `unsafe` code.