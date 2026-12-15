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
/// Performs the Fast Fourier Transform on the input array `x` and stores the result in `X`.
pub fn fft(x: &[FftComplex], X: &mut [FftComplex], logsize: usize) {
    assert_eq!(x.len(), X.len());
    assert_eq!(x.len(), 1 << logsize);
    rader(x, X, logsize);
    fft_raw(X, logsize);
}
/// Performs the Rader's algorithm on the input array `array` and stores the result in `target`.
pub fn rader(array: &[FftComplex], target: &mut [FftComplex], logsize: usize) {
    let size = 1 << logsize;
    let shift = usize::BITS as usize - logsize;
    for (n, reversed_n) in (0..size).zip(bit_reverse_iterator(size, shift)) {
        target[reversed_n].copy(&array[n]);
    }
}

fn bit_reverse_iterator(mut size: usize, shift: usize) -> impl Iterator<Item=usize> {
    let mut reversed_n = 0;
    std::iter::from_fn(move || {
        if size == 0 {
            None
        } else {
            size -= 1;
            reversed_n = next_reversed_n(reversed_n, shift);
            Some(reversed_n)
        }
    })
}

/// Performs the raw FFT on the input array `x`.
pub fn fft_raw(x: &mut [FftComplex], logsize: usize) {
    if logsize == 0 {
        return;
    }

    let end = 1 << logsize;

    butterfly(x, 2);

    if logsize == 1 {
        return;
    }

    butterfly(x, 4);

    if logsize == 2 {
        return;
    }

    for step in (8..=end).step_by(8) {
        butterfly(x, step);
    }
}

fn butterfly(x: &mut [FftComplex], step: usize) {
    let half = step / 2;
    let mut unit = FftComplex { real: 0.0, imag: 0.0 };
    for p in x.chunks_mut(step) {
        let mut t = FftComplex { real: 0.0, imag: 0.0 };
        let mut u = FftComplex { real: 0.0, imag: 0.0 };

        unit.unit_root_recip(step);
        t.copy(&p[half]);
        u.copy(&p[0]);
        p[0].copy(&u.add(&t));
        p[half].copy(&u.sub(&t));

        if half <= 1 {
            continue;
        }

        t.copy(&unit.mul(&p[half + 1]));
        u.copy(&p[1]);
        p[1].copy(&u.add(&t));
        p[half + 1].copy(&u.sub(&t));

        for (i, j) in (2..half).enumerate().map(|(i, _)| (i + 2, i + half + 2)) {
            unit.self_mul(&unit);
            t.copy(&unit.mul(&p[j]));
            u.copy(&p[i]);
            p[i].copy(&u.add(&t));
            p[j].copy(&u.sub(&t));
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
    for (n, reversed_n) in (1..size-1).zip(bit_reverse_iterator(size, shift).skip(1)) {
        if n < reversed_n {
            FftComplex::swap(array, n, reversed_n);
        }
    }
}
```

This Rust translation closely follows the logic and structure of the original C code while adhering to Rust's safety and idioms. The `bit_reverse_iterator` function is used to generate the reversed indices needed for the Rader's algorithm, ensuring that the implementation remains efficient and clean.