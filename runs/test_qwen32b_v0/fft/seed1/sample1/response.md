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
    while n < (1 << half) {
        half /= 2;
    }
    n >>= half;
    count += half;
    while half > 0 {
        half /= 2;
        if n < (1 << half) {
            continue;
        }
        n >>= half;
        count += half;
    }
    std::mem::size_of::<usize>() * 8 - count
}

/// Computes the next reversed number given `reversed_n` and `shift`.
pub fn next_reversed_n(mut reversed_n: usize, shift: usize) -> usize {
    reversed_n <<= shift;
    let count_leading_ones = fft_clz(!reversed_n);
    reversed_n <<= count_leading_ones;  /* remove leading ones */
    reversed_n |= 1 << (std::mem::size_of::<usize>() * 8 - 1);
    reversed_n >>= (shift + count_leading_ones);
    reversed_n
}

/// Performs the Rader's algorithm on the input array `array` and stores the result in `target`.
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
    for (n, reversed_n) in (0..size).zip((0..size).scan(0, |reversed_n, _| {
        let next = next_reversed_n(*reversed_n, shift);
        *reversed_n = next;
        Some(next)
    })) {
        target[reversed_n].copy(&array[n]);
    }
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let size = 1 << logsize;
    let mut step = 2;

    // First two steps are handled separately
    do_butterfly(x, step);
    step *= 2;
    if logsize == 1 {
        return;
    }
    do_butterfly(x, step);
    step *= 2;
    if logsize == 2 {
        return;
    }

    // Generic butterfly in a loop
    while step <= size {
        do_butterfly(x, step);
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

/// Performs the in-place Rader's algorithm on the input array `array`.
pub fn rader_inplace(array: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
    for n in 1..size - 1 {
        let mut reversed_n = next_reversed_n(size >> 1, shift);
        if n < reversed_n {
            FftComplex::swap(array, n, reversed_n);
        }
        reversed_n = next_reversed_n(reversed_n, shift);
    }
}

/// Helper function to perform the butterfly operation.
fn do_butterfly(x: &mut [FftComplex], step: usize) {
    let mut unit = FftComplex { real: 0.0, imag: 0.0 };
    unit.unit_root_recip(step);
    let half = step / 2;
    for p in x.chunks_exact_mut(step) {
        // i == 0, j == half
        let mut t = p[half];
        let mut u = p[0];
        p[0] = u.add(&t);
        p[half] = u.sub(&t);
        if half <= 1 {
            continue;
        }
        // i == 1, j == half + 1
        let mut root = unit.clone();
        t = root.mul(&p[half + 1]);
        u = p[1];
        p[1] = u.add(&t);
        p[half + 1] = u.sub(&t);
        for (i, j) in (2..half).zip((half + 2..step)) {
            root.self_mul(&unit);
            t = root.mul(&p[j]);
            u = p[i];
            p[i] = u.add(&t);
            p[j] = u.sub(&t);
        }
    }
}
```

This Rust code implements the FFT algorithms provided in the C code, ensuring that all operations are performed safely without using `unsafe` blocks. Each function is translated to match the behavior of the corresponding C function, and the `FftComplex` struct methods implement the complex number operations needed for the FFT calculations.