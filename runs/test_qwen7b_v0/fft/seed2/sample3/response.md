### FILE: src/fft.rs
```rust
// Import necessary modules
use std::mem::swap;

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
        let temp_real = self.real * other.real - self.imag * other.imag;
        let temp_imag = self.real * other.imag + self.imag * other.real;
        self.real = temp_real;
        self.imag = temp_imag;
    }

    fn copy(&mut self, other: &FftComplex) {
        *self = *other;
    }

    fn swap(array: &mut [FftComplex], a: usize, b: usize) {
        swap(&mut array[a], &mut array[b]);
    }

    fn set_one(&mut self) {
        self.real = 1.0;
        self.imag = 0.0;
    }

    fn unit_root_recip(&mut self, n: usize) {
        let angle = -2.0 * std::f32::consts::PI / n as f32;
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
    let count_leading_ones = reversed_n.leading_ones();
    reversed_n = reversed_n << count_leading_ones;  // Remove leading ones
    reversed_n |= 1 << (std::mem::size_of::<usize>() * 8 - 1);  // Set the highest bit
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
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
    for n in 0..size {
        target[next_reversed_n(n, shift)] = array[n];
    }
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let size = 1 << logsize;
    let mut begin = &mut x[..];
    let mut end = &mut x[size..];

    butterfly(begin, end, 2);

    if logsize == 1 {
        return;
    }

    butterfly(begin, end, 4);

    if logsize == 2 {
        return;
    }

    for step in (8..=size).step_by(2) {
        butterfly(begin, end, step);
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
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
    for n in 1..(size - 1) {
        if n < (size >> 1) {
            array.swap(n, size - n - 1);
        }
    }
}

fn butterfly(begin: &mut [FftComplex], end: &mut [FftComplex], step: usize) {
    let unit = FftComplex {
        real: 1.0,
        imag: 0.0,
    };
    let half = step / 2;
    for p in begin.chunks_exact_mut(step) {
        let mut t = p[half].add(&p[0]);
        let mut u = p[half].sub(&p[0]);
        if half <= 1 {
            continue;
        }
        let mut root = unit;
        for i in 1..half {
            root.self_mul(&unit);
            t = root.mul(&p[i]).add(&p[half + i]);
            u = root.mul(&p[half + i]).sub(&p[half + i]);
        }
        p[0] = t.add(&u);
        p[half] = t.sub(&u);
    }
}
```