### FILE: src/fft.rs
```rust
// Import necessary modules
use std::f32::consts::PI;

// Define the FftComplex struct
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
        let temp_real = self.real * other.real - self.imag * other.imag;
        self.imag = self.real * other.imag + self.imag * other.real;
        self.real = temp_real;
    }

    fn copy(&mut self, other: &FftComplex) {
        *self = *other;
    }

    fn swap(array: &mut [FftComplex], a: usize, b: usize) {
        array.swap(a, b);
    }

    fn set_one(&mut self) {
        self.real = 1.0;
        self.imag = 0.0;
    }

    fn unit_root_recip(&mut self, n: usize) {
        self.real = PI / n.cos();
        self.imag = -PI / n.sin();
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
    let count_leading_ones = reversed_n.leading_zeros() as usize;
    reversed_n <<= count_leading_ones;
    reversed_n |= 1 << (32 - shift - count_leading_ones);
    reversed_n >>= (shift + count_leading_ones);
    reversed_n
}

/// Performs the Fast Fourier Transform on the input array `x` and stores the result in `X`.
pub fn fft(x: &[FftComplex], X: &mut [FftComplex], logsize: usize) {
    rader(x, X, logsize);
    fft_raw(X, logsize);
}

/// Performs the Rader's algorithm on the input array `array` and stores the result in `target`.
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = 32 - logsize;
    for n in 0..size {
        let reversed_n = next_reversed_n(n, shift);
        target[reversed_n] = array[n];
    }
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let begin = x.as_mut_ptr();
    let end = unsafe { begin.add((1 << logsize)) };

    butterflies(begin, end, 2);

    if logsize == 1 {
        return;
    }

    butterflies(begin, end, 4);

    if logsize == 2 {
        return;
    }

    for step in 8..=1 << logsize {
        butterflies(begin, end, step);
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
    let shift = 32 - logsize;
    for n in 1..size - 1 {
        if n < size >> 1 {
            array.swap(n, size >> 1 + n);
        }
        let reversed_n = next_reversed_n(n, shift);
        array.swap(n, reversed_n);
    }
}

fn butterflies(begin: *mut FftComplex, end: *const FftComplex, step: usize) {
    let unit = FftComplex::unit_root(step);
    let half = step / 2;
    let mut p = begin;
    while p != end {
        let mut t = (*p.add(half)).add(&(*p));
        let mut u = (*p).sub(&(*p.add(half)));
        if half <= 1 {
            p = unsafe { p.add(step) };
            continue;
        }

        let mut root = unit;
        t = root.mul(&t).add(&u);
        u = root.mul(&u).sub(&t);
        for i in 2..half {
            root.self_mul(&unit);
            t = root.mul(&(*p.add(i))).add(&(*p));
            u = root.mul(&(*p)).sub(&t);
        }

        p = unsafe { p.add(step) };
    }
}

impl FftComplex {
    fn unit_root(step: usize) -> FftComplex {
        FftComplex {
            real: PI / step.cos(),
            imag: -PI / step.sin(),
        }
    }
}
```