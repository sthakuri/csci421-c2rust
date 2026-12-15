### FILE: src/closed_syncmers.rs

```rust
// Import necessary modules
use std::collections::HashMap;

// Struct Definitions
#[derive(Debug, Clone)]
pub struct MinimizerResult {
    pub minimizer_hash: u128,
    pub kmer_position: usize,
    pub smer_position: usize,
}

// Function Declarations
pub fn compute_closed_syncmers(sequence_input: &str, len: i32, k: i32, s: i32, results: &mut Vec<MinimizerResult>, num_results: &mut i32) {
    let len = len as usize;
    let k = k as usize;
    let s = s as usize;
    
    if len < k {
        eprintln!("Sequence length is less than K");
        return;
    }

    let num_s_mers = len - s + 1;
    let mut s_mer_hashes = vec![0u128; num_s_mers];

    // Precompute all s-mer hashes
    let mut hash_fwd: u128 = 0;
    let mut hash_rev: u128 = 0;
    let mask: u128 = ((1u128 << (2 * s)) - 1);
    let rc_shift: u32 = 2 * (s as u32 - 1);

    for i in 0..len {
        let base = base_to_bits(sequence_input.chars().nth(i).unwrap());
        hash_fwd = ((hash_fwd << 2) | base) & mask;
        let comp_base = complement_base(base);
        hash_rev = ((hash_rev >> 2) | (comp_base as u128 << rc_shift)) & mask;
        if i >= s - 1 {
            let s_mer_pos = i - s + 1;
            let canonical_hash = if hash_fwd < hash_rev { hash_fwd } else { hash_rev };
            s_mer_hashes[s_mer_pos] = canonical_hash;
        }
    }

    // Initialize deque
    let window_size = k - s + 1;
    let mut deque: Vec<usize> = Vec::with_capacity(num_s_mers);
    let mut front = 0;
    let mut back = 0;

    // Use deque to find minimal s-mers in O(N)
    for i in 0..num_s_mers {
        while back > front && s_mer_hashes[deque[back - 1]] > s_mer_hashes[i] {
            back -= 1;
        }
        deque.push(i);
        if i >= window_size && deque[front] <= i - window_size {
            front += 1;
        }

        // Check for closed syncmer condition
        if i >= window_size - 1 {
            let min_pos = deque[front];
            let kmer_pos = i - window_size + 1;
            if min_pos == kmer_pos || min_pos == kmer_pos + K - S {
                results.push(MinimizerResult {
                    minimizer_hash: s_mer_hashes[min_pos],
                    kmer_position: kmer_pos,
                    smer_position: min_pos,
                });
                *num_results += 1;
            }
        }
    }
}

fn base_to_bits(base: char) -> u8 {
    match base.to_ascii_uppercase() {
        'A' => 0,
        'C' => 1,
        'G' => 2,
        'T' => 3,
        _ => 0, // Treat unknown as 'A'
    }
}

fn complement_base(base: u8) -> u8 {
    3 - base // Complement: A<->T, C<->G
}

fn add_minimizer(results: &mut Vec<MinimizerResult>, size: &mut i32, minimizer_hash: u128, kmer_position: usize, smer_position: usize) {
    results.push(MinimizerResult {
        minimizer_hash,
        kmer_position,
        smer_position,
    });
    *size += 1;
}
```

### FILE: src/closed_syncmers_naive.rs

```rust
// Import necessary modules
use crate::closed_syncmers::{MinimizerResult};

// Function Declarations
pub fn compute_closed_syncmers_naive(sequence: &str, seq_len: usize, k: i32, s: i32, results: &mut Vec<MinimizerResult>, num_results: &mut i32) {
    let k = k as usize;
    let s = s as usize;

    let mask: u128 = ((1u128 << (2 * s)) - 1);

    // For each k-mer in the sequence
    for i in 0..=seq_len - k {
        let mut min_hash: u128 = u128::MAX;
        let mut min_pos_in_kmer = 0;

        // For each s-mer within the k-mer, compute its hash
        for j in 0..=k - s {
            let s_mer_pos = i + j;
            let mut hash_fwd: u128 = 0;
            let mut hash_rev: u128 = 0;

            // Compute forward hash
            for k in 0..s {
                let base = base_to_bits(sequence.chars().nth(s_mer_pos + k).unwrap());
                hash_fwd = (hash_fwd << 2) | base;
            }
            hash_fwd &= mask;

            // Compute reverse complement hash
            for k in 0..s {
                let pos = s_mer_pos + s - 1 - k;
                let base = base_to_bits(sequence.chars().nth(pos).unwrap());
                let comp_base = complement_base(base);
                hash_rev = (hash_rev << 2) | comp_base as u128;
            }
            hash_rev &= mask;

            // Compute canonical hash of that s-mer
            let canonical_hash = if hash_fwd < hash_rev { hash_fwd } else { hash_rev };
            if canonical_hash < min_hash {
                min_hash = canonical_hash;
                min_pos_in_kmer = j;
            }
        }

        // Check if the minimal s-mer is at the first or last position within the k-mer
        if min_pos_in_kmer == 0 || min_pos_in_kmer == k - s {
            // Record the position and minimizer hash
            results.push(MinimizerResult {
                kmer_position: i,
                smer_position: i + min_pos_in_kmer,
                minimizer_hash: min_hash,
            });
            *num_results += 1;
        }
    }
}

fn base_to_bits(base: char) -> u8 {
    match base.to_ascii_uppercase() {
        'A' => 0,
        'C' => 1,
        'G' => 2,
        'T' => 3,
        _ => 0, // Treat unknown as 'A'
    }
}

fn complement_base(base: u8) -> u8 {
    3 - base // Complement: A<->T, C<->G
}
```