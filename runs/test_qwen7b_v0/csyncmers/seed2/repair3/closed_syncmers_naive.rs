// Import necessary modules
use crate::closed_syncmers::{MinimizerResult};
use std::collections::VecDeque;

// Function Declarations
pub fn compute_closed_syncmers_naive(sequence: &str, seq_len: usize, k: i32, s: i32, results: &mut Vec<MinimizerResult>, num_results: &mut i32) {
    *num_results = 0;
    let mask = (((1u128) << (2 * s)) - 1);

    // For each k-mer in the sequence
    for i in 0..=seq_len.checked_sub(k as usize).unwrap_or(0) {
        let mut min_hash = u128::MAX;
        let mut min_pos_in_kmer = 0;

        // For each s-mer within the k-mer, compute its hash
        for j in 0..=k.checked_sub(s as usize).unwrap_or(0) {
            let s_mer_pos = i + j as usize;
            let mut hash_fwd = 0u128;
            let mut hash_rev = 0u128;

            // Compute forward hash
            for k in 0..s {
                let base = base_to_bits(sequence.chars().nth(s_mer_pos + k as usize).unwrap());
                hash_fwd = (hash_fwd << 2) | base;
            }
            hash_fwd &= mask;

            // Compute reverse complement hash
            for k in 0..s {
                let pos = s_mer_pos + s - 1 - k as usize;
                let base = base_to_bits(sequence.chars().nth(pos).unwrap());
                let comp_base = complement_base(base);
                hash_rev = (hash_rev << 2) | ((comp_base as u128) << (2 * (s - 1 - k as usize)));
            }
            hash_rev &= mask;

            // Compute canonical hash of that s-mer
            let canonical_hash = if hash_fwd < hash_rev { hash_fwd } else { hash_rev };
            if canonical_hash < min_hash {
                min_hash = canonical_hash;
                min_pos_in_kmer = j as usize;
            }
        }

        // Check if the minimal s-mer is at the first or last position within the k-mer
        if min_pos_in_kmer == 0 || min_pos_in_kmer == k.checked_sub(s as usize).unwrap_or(0) as usize {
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
