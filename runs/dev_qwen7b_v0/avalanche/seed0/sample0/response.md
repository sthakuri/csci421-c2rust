```rust
use std::io::{Read, Write};
use std::mem::size_of;

/// Prototypical hash function: converts a key of bytes to a hash value,
/// represented as an array of 32-bit blocks.
pub type HashFn = fn(key: &[u8], hash_value: &mut [u32]);

/// Simple matrix structure.
pub struct Matrix {
    pub n_rows: usize,
    pub n_cols: usize,
    pub vals: Vec<f64>,
}

impl Matrix {
    /// Allocate a matrix with the given number of rows and columns.
    pub fn matrix_alloc(n_rows: usize, n_cols: usize) -> Self {
        let n_vals = n_rows * n_cols;
        Matrix {
            n_rows,
            n_cols,
            vals: vec![0.0; n_vals],
        }
    }

    /// Print the matrix to the given writer using the specified format.
    pub fn matrix_fprintf(&self, fout: &mut dyn Write, format: &str) {
        for row in 0..self.n_rows {
            for col in 0..self.n_cols {
                write!(fout, "{}", format).unwrap();
                write!(fout, " {}", self.matrix_get(row, col)).unwrap();
            }
            writeln!(fout).unwrap();
        }
    }

    /// Get value from the matrix at (row, col).
    pub fn matrix_get(&self, row: usize, col: usize) -> f64 {
        self.vals[row * self.n_cols + col]
    }

    /// Set value in the matrix at (row, col).
    pub fn matrix_set(&mut self, row: usize, col: usize, val: f64) {
        self.vals[row * self.n_cols + col] = val;
    }
}

/// Avalanche test for hash function.
///
/// All test keys are read successively from the stream `ins`, and the probability
/// that flipping i-th input bit affects the j-th output bit is recorded as the
/// ij-th entry of the matrix.
///
/// All keys read have the same length, so that the key length and size of the
/// hash value (in words) are parameterized by the row and columns of the matrix.
pub fn avalanche(hash: HashFn, ins: &mut dyn Read, max_iter: u64, results: &mut Matrix) {
    let key_size = results.n_rows / 8;
    let hash_words = results.n_cols / 32;

    let mut key = vec![0u8; key_size];
    let mut hvalue = vec![0u32; hash_words];
    let mut htemp = vec![0u32; hash_words];

    let mut key_count = 0;
    while key_count < max_iter {
        let n_in = ins.read_exact(&mut key).map_err(|_| std::io::Error::new(std::io::ErrorKind::Other, "Failed to read key")).unwrap();
        if n_in < key_size {
            break;
        }

        hash(&key, &mut hvalue);
        key_count += 1;

        for i_byte in 0..key_size {
            for i_bit in 0..8 {
                let row = i_byte * 8 + i_bit;

                // flip the i-th bit of this byte and re-hash
                let i_mask = 1 << (7 - i_bit);
                key[i_byte] ^= i_mask;
                hash(&key, &mut htemp);
                key[i_byte] ^= i_mask;

                for j_word in 0..hash_words {
                    for j_bit in 0..32 {
                        let col = j_word * 32 + j_bit;

                        // test whether hvalue & htemp differ at j-th bit.
                        let j_mask = 1 << (31 - j_bit);
                        if (hvalue[j_word] ^ htemp[j_word]) & j_mask != 0 {
                            let curr = results.matrix_get(row, col);
                            results.matrix_set(row, col, curr + 1.0);
                        }
                    }
                }
            }
        }
    }

    if key_count > 0 {
        // convert matrix entries to the mean values
        for val in results.vals.iter_mut() {
            *val /= key_count as f64;
        }
    }
}
```
```rust
use std::fs::File;
use std::io::{BufReader, BufWriter};

fn main() {
    let hash_fn: HashFn = |key: &[u8], hash_value: &mut [u32]| {
        // Placeholder hash function, replace with actual hash function
        hash_value[0] = 0;
        for &byte in key {
            hash_value[0] ^= (byte as u32) << 24;
        }
    };

    let mut matrix = Matrix::matrix_alloc(8, 32);
    let input_file = File::open("input.bin").expect("Failed to open input file");
    let reader = BufReader::new(input_file);
    let mut writer = BufWriter::new(File::create("output.txt").expect("Failed to create output file"));

    avalanche(hash_fn, reader, 1000, &mut matrix);
    matrix.matrix_fprintf(&mut writer, "%.4f");
}
```