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
        let real = self.real * other.real - self.imag * other.imag;
        let imag = self.real * other.imag + self.imag * other.real;
        self.real = real;
        self.imag = imag;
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
        let angle = 2.0 * PI / n as f32;
        self.real = angle.cos();
        self.imag = -angle.sin();
    }
}

// Function Declarations
/// Returns the number of leading zeros in the binary representation of `n`.
pub fn fft_clz(mut n: usize) -> usize {
    if n == 0 {
        return std::mem::size_of::<usize>() * 8;
    }
    let mut count = 1;
    let mut half = std::mem::size_of::<usize>() * 4;
    while half > 0 {
        if n >> half == 0 {
            count += half;
            half >>= 1;
        } else {
            n >>= half;
            half >>= 1;
        }
    }
    std::mem::size_of::<usize>() * 8 - count
}

/// Computes the next reversed number given `reversed_n` and `shift`.
pub fn next_reversed_n(mut reversed_n: usize, shift: usize) -> usize {
    reversed_n <<= shift;
    let count_leading_ones = fft_clz(!reversed_n);
    reversed_n <<= count_leading_ones;  // remove leading ones
    reversed_n |= 1 << (std::mem::size_of::<usize>() * 8 - 1);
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
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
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

    do_butterfly(x, 2);

    if logsize == 1 {
        return;
    }

    do_butterfly(x, 4);

    if logsize == 2 {
        return;
    }

    for step in (8..=size).step_by(8) {
        do_butterfly(x, step);
    }
}

fn do_butterfly(x: &mut [FftComplex], step: usize) {
    let half = step / 2;
    let mut unit = FftComplex { real: 1.0, imag: 0.0 };
    let unitroot = FftComplex {
        real: (2.0 * PI / step as f32).cos(),
        imag: -(2.0 * PI / step as f32).sin(),
    };

    for p in x.chunks_mut(step) {
        let mut t = p[half];
        let mut u = p[0];
        p[0] = u.add(&t);
        p[half] = u.sub(&t);

        if half <= 1 {
            continue;
        }

        let mut t = p[half + 1];
        let mut u = p[1];
        t = t.mul(&unit);
        p[1] = u.add(&t);
        p[half + 1] = u.sub(&t);

        for (i, j) in (2..half).enumerate() {
            let i = i + 2;
            let j = j + half + 2;
            unit.self_mul(&unitroot);
            t = p[j].mul(&unit);
            u = p[i];
            p[i] = u.add(&t);
            p[j] = u.sub(&t);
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
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
    let mut reversed_n = size >> 1;
    for n in 1..size - 1 {
        if n < reversed_n {
            FftComplex::swap(array, n, reversed_n);
        }
        reversed_n = next_reversed_n(reversed_n, shift);
    }
}
```

This Rust translation adheres to the rules you've specified, maintaining the public interface exactly as given and implementing the functionality in a safe and idiomatic manner using only the Rust standard library.