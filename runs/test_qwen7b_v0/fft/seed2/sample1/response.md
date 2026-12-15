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
    // Add two complex numbers
    fn add(&self, other: &FftComplex) -> FftComplex {
        FftComplex {
            real: self.real + other.real,
            imag: self.imag + other.imag,
        }
    }

    // Subtract two complex numbers
    fn sub(&self, other: &FftComplex) -> FftComplex {
        FftComplex {
            real: self.real - other.real,
            imag: self.imag - other.imag,
        }
    }

    // Multiply two complex numbers
    fn mul(&self, other: &FftComplex) -> FftComplex {
        FftComplex {
            real: self.real * other.real - self.imag * other.imag,
            imag: self.real * other.imag + self.imag * other.real,
        }
    }

    // Self-multiply by another complex number
    fn self_mul(&mut self, other: &FftComplex) {
        let new_real = self.real * other.real - self.imag * other.imag;
        let new_imag = self.real * other.imag + self.imag * other.real;
        self.real = new_real;
        self.imag = new_imag;
    }

    // Copy another complex number into this one
    fn copy(&mut self, other: &FftComplex) {
        *self = *other;
    }

    // Swap two elements in an array
    fn swap(array: &mut [FftComplex], a: usize, b: usize) {
        array.swap(a, b);
    }

    // Set this complex number to one
    fn set_one(&mut self) {
        self.real = 1.0;
        self.imag = 0.0;
    }

    // Set this complex number to the reciprocal of a unit root
    fn unit_root_recip(&mut self, n: usize) {
        self.real = PI / n.cos();
        self.imag = -PI / n.sin();
    }
}

// Return the number of leading zeros in the binary representation of `n`
pub fn fft_clz(n: usize) -> usize {
    n.leading_zeros() as usize
}

// Compute the next reversed number given `reversed_n` and `shift`
pub fn next_reversed_n(reversed_n: usize, shift: usize) -> usize {
    let mut shifted = reversed_n << shift;
    let leading_ones = shifted.leading_ones();
    shifted <<= leading_ones;
    shifted |= 1 << (std::mem::size_of::<usize>() * 8 - 1);
    shifted >>= shift + leading_ones;
    shifted
}

// Perform the Fast Fourier Transform on the input array `x` and store the result in `X`
pub fn fft(x: &[FftComplex], X: &mut [FftComplex], logsize: usize) {
    rader(x, X, logsize);
    fft_raw(X, logsize);
}

// Perform the Rader's algorithm on the input array `array` and store the result in `target`
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
    for n in 0..size {
        let mut reversed_n = n;
        for _ in 0..shift {
            reversed_n <<= 1;
            if !(reversed_n & (1 << shift)) != 0 {
                reversed_n ^= 1 << shift;
            }
        }
        target[reversed_n] = array[n];
    }
}

// Perform the raw FFT on the input array `x`
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let size = 1 << logsize;
    let mut step = 2;

    while step <= size {
        for i in (0..size).step_by(step) {
            for j in 0..(step / 2) {
                let mut t = x[i + j + step / 2].add(&x[i + j]);
                let mut u = x[i + j].sub(&x[i + j + step / 2]);

                if step == 2 {
                    x[i + j] = t;
                    x[i + j + step / 2] = u;
                    continue;
                }

                let mut root = FftComplex::new(0.0, 0.0);
                root.unit_root_recip(step);

                t = t.mul(&root);
                u = u.mul(&root);

                x[i + j] = u.add(&t);
                x[i + j + step / 2] = u.sub(&t);
            }
        }
        step *= 2;
    }
}

// Perform the in-place FFT on the input array `x`
pub fn fft_inplace(x: &mut [FftComplex], logsize: usize) {
    rader_inplace(x, logsize);
    fft_raw(x, logsize);
}

// Perform the in-place Rader's algorithm on the input array `array`
pub fn rader_inplace(array: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = std::mem::size_of::<usize>() * 8 - logsize;
    for n in 1..size {
        if n < size / 2 {
            array.swap(n, size - 1 - n);
        }
    }
}
```

This Rust implementation follows the structure and functionality of the provided C code, ensuring that all operations are performed safely without using `unsafe`. The `FftComplex` struct is used to handle complex numbers, and the various FFT-related functions implement the algorithms from the original C code.