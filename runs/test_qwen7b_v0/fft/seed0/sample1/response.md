### FILE: src/fft.rs
```rust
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
        self.real = PI * 2.0 / n.cos();
        self.imag = -PI * 2.0 / n.sin();
    }
}

// Function Declarations
/// Returns the number of leading zeros in the binary representation of `n`.
pub fn fft_clz(n: usize) -> usize {
    n.leading_zeros() as usize
}

/// Computes the next reversed number given `reversed_n` and `shift`.
pub fn next_reversed_n(mut reversed_n: usize, shift: usize) -> usize {
    let mut count_leading_ones = reversed_n.count_ones();
    reversed_n <<= count_leading_ones;
    reversed_n |= 1 << (usize::BITS - 1);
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
    let shift = usize::BITS - logsize;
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
    let mut step = 2;
    let mut begin = &mut x[..];

    while step <= size {
        let half = step / 2;
        for p in begin.chunks_exact_mut(step) {
            for i in 0..half {
                let t = p[half + i].add(&p[i]);
                let u = p[half + i].sub(&p[i]);
                p[i] = t.add(&u);
                p[half + i] = t.sub(&u);
                if half > 1 {
                    let mut root = FftComplex::new(0.0, 0.0);
                    root.unit_root_recip(step);
                    for j in 2..half {
                        root.self_mul(&root);
                        let t = root.mul(&p[half + j]).add(&p[j]);
                        let u = p[j].sub(&t);
                        p[j] = t;
                        p[half + j] = u;
                    }
                }
            }
        }
        begin = &mut begin[chunks_step(step)];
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
    for n in 1..size - 1 {
        if n < next_reversed_n(n, shift) {
            array.swap(n, next_reversed_n(n, shift));
        }
    }
}

fn chunks_step(step: usize) -> usize {
    step / 2
}
```