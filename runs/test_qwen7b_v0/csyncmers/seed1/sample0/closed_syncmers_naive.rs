// Import necessary modules
use crate::closed_syncmers::{MinimizerResult};

// Function Declarations
pub fn compute_closed_syncmers_naive(sequence: &str, seq_len: usize, k: i32, s: i32, results: &mut Vec<MinimizerResult>, num_results: &mut i32) {
    let k = k as usize;
    let s = s as usize;

    let mut min_hash = u128::MAX;
    let mut min_pos_in_kmer = 0;

    for i in 0..=seq_len - k {
        let mut local_min_hash = u128::MAX;
        let mut local_min_pos_in_kmer = 0;

        for j in 0..=k - s {
            let s_mer_pos = i + j;
            let mut hash_fwd = 0u128;
            let mut hash_rev = 0u128;

            for l in 0..s {
                let base = base_to_bits(sequence.chars().nth(s_mer_pos + l).unwrap());
                hash_fwd = (hash_fwd << 2) | base;
            }
            hash_fwd &= (((1u128) << (2 * s)) - 1);

            for l in 0..s {
                let pos = s_mer_pos + s - 1 - l;
                let base = base_to_bits(sequence.chars().nth(pos).unwrap());
                let comp_base = complement_base(base);
                hash_rev = (hash_rev << 2) | comp_base;
            }
            hash_rev &= (((1u128) << (2 * s)) - 1);

            let canonical_hash = if hash_fwd < hash_rev { hash_fwd } else { hash_rev };
            if canonical_hash < local_min_hash {
                local_min_hash = canonical_hash;
                local_min_pos_in_kmer = j;
            }
        }

        if local_min_hash < min_hash {
            min_hash = local_min_hash;
            min_pos_in_kmer = local_min_pos_in_kmer;
        }

        if min_pos_in_kmer == 0 || min_pos_in_kmer == k - s {
            results.push(MinimizerResult {
                minimizer_hash: min_hash,
                kmer_position: i,
                smer_position: i + min_pos_in_kmer,
            });
            *num_results += 1;
        }
    }
}
