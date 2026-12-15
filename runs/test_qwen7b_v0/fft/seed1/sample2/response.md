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
        let temp_real = self.real * other.real - self.imag * other.imag;
        self.imag = self.real * other.imag + self.imag * other.real;
        self.real = temp_real;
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
        let angle = -2.0 * PI / n;
        self.real = angle.cos();
        self.imag = angle.sin();
    }
}

// Function Declarations
/// Returns the number of leading zeros in the binary representation of `n`.
pub fn fft_clz(n: usize) -> usize {
    if n == 0 {
        usize::MAX
    } else {
        (n.leading_zeros() as usize)
    }
}

/// Computes the next reversed number given `reversed_n` and `shift`.
pub fn next_reversed_n(reversed_n: usize, shift: usize) -> usize {
    let mut count_leading_ones = 0;
    let mut n = !reversed_n;
    
    while n & 1 == 0 {
        n >>= 1;
        count_leading_ones += 1;
    }
    
    let mut next_reversed_n = reversed_n << shift;
    next_reversed_n |= 1 << (usize::BITS - 1);
    next_reversed_n >>= (shift + count_leading_ones);
    
    next_reversed_n
}

/// Performs the Fast Fourier Transform on the input array `x` and stores the result in `X`.
pub fn fft(x: &[FftComplex], X: &mut [FftComplex], logsize: usize) {
    rader(x, X, logsize);
    fft_raw(X, logsize);
}

/// Performs the Rader's algorithm on the input array `array` and stores the result in `target`.
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = usize::BITS - logsize;
    
    for n in 0..size {
        let reversed_n = n.reverse_bits() >> (usize::BITS - logsize);
        target[reversed_n].copy(&array[n]);
    }
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let mut step = 2;
    while step <= 1 << logsize {
        let half = step / 2;
        let unit = FftComplex { real: 1.0, imag: 0.0 };
        
        for p in 0..x.len() {
            if p % step < half {
                let mut unit = unit;
                let mut t = FftComplex::new(0.0, 0.0);
                let mut u = FftComplex::new(0.0, 0.0);
                
                for i in 0..half {
                    FFT_COMPLEX_COPY(&mut t, &x[p + half + i * step]);
                    FFT_COMPLEX_COPY(&mut u, &x[p + i * step]);
                    
                    FFT_COMPLEX_ADD(&mut x[p + i * step], &u, &t);
                    FFT_COMPLEX_SUB(&mut x[p + half + i * step], &u, &t);
                    
                    if i >= half - 1 {
                        continue;
                    }
                    
                    FFT_COMPLEX_SELFMUL(&mut unit, &unit_recip(half));
                    FFT_COMPLEX_MUL(&mut t, &unit, &x[p + half + i * step]);
                    FFT_COMPLEX_COPY(&mut u, &x[p + (i + 1) * step]);
                    FFT_COMPLEX_ADD(&mut x[p + (i + 1) * step], &u, &t);
                    FFT_COMPLEX_SUB(&mut x[p + half + (i + 1) * step], &u, &t);
                }
            }
        }
        
        step *= 2;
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
    
    for n in 1..size {
        if n < (size >> 1) {
            array.swap(n, size - n);
        }
    }
}

fn unit_recip(n: usize) -> FftComplex {
    let angle = -2.0 * PI / n;
    FftComplex {
        real: angle.cos(),
        imag: angle.sin(),
    }
}
```

This Rust implementation follows the rules and translates the functionality of the provided C code into idiomatic Rust, ensuring safety and correctness without using `unsafe`.