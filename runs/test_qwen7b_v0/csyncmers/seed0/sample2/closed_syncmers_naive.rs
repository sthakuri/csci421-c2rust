// Import necessary modules
use crate::closed_syncmers::{MinimizerResult};

// Function Declarations
pub fn compute_closed_syncmers_naive(sequence: &str, seq_len: usize, k: i32, s: i32, results: &mut Vec<MinimizerResult>, num_results: &mut i32) {
    let mask = (((1u128) << (2 * s)) - 1) as u128;

    for i in 0..=seq_len - k as usize {
        let mut min_hash = u128::MAX;
        let mut min_pos_in_kmer = 0;

        for j in 0..=(k - s) as usize {
            let s_mer_pos = i + j;
            let mut hash_fwd = 0;
            let mut hash_rev = 0;

            for k in 0..s {
                let base_char = sequence.chars().nth(s_mer_pos + k).unwrap();
                let base = base_to_bits(base_char);
                hash_fwd = (hash_fwd << 2) | base as u128;
            }
            hash_fwd &= mask;

            for k in 0..s {
                let pos = s_mer_pos + s - 1 - k;
                let base_char = sequence.chars().nth(pos).unwrap();
                let base = base_to_bits(base_char);
                let comp_base = complement_base(base);
                hash_rev = (hash_rev << 2) | comp_base as u128;
            }
            hash_rev &= mask;

            let canonical_hash = if hash_fwd < hash_rev { hash_fwd } else { hash_rev };
            if canonical_hash < min_hash {
                min_hash = canonical_hash;
                min_pos_in_kmer = j;
            }
        }

        if min_pos_in_kmer == 0 || min_pos_in_kmer == k as usize - s {
            results.push(MinimizerResult {
                minimizer_hash: min_hash,
                kmer_position: i,
                smer_position: i + min_pos_in_kmer,
            });
            *num_results += 1;
        }
    }
}
