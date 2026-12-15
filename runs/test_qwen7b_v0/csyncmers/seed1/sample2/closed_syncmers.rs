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

    let mut s_mer_hashes: HashMap<usize, u128> = HashMap::new();
    let mask = ((1u128 << (2 * s)) - 1) as u128;

    // Precompute all s-mer hashes
    let mut hash_fwd = 0u128;
    let mut hash_rev = 0u128;
    let rc_shift = 2 * (s - 1);

    for i in 0..len {
        let base = base_to_bits(sequence_input.chars().nth(i).unwrap());
        hash_fwd = ((hash_fwd << 2) | base as u128) & mask;
        let comp_base = complement_base(base);
        hash_rev = ((hash_rev >> 2) | (comp_base as u128 << rc_shift)) & mask;
        if i >= s - 1 {
            let s_mer_pos = i - s + 1;
            let canonical_hash = if hash_fwd < hash_rev { hash_fwd } else { hash_rev };
            s_mer_hashes.insert(s_mer_pos, canonical_hash);
        }
    }

    // Initialize deque
    let window_size = k - s + 1;
    let mut deque: Vec<usize> = Vec::new();

    // Use deque to find minimal s-mers in O(N)
    for i in 0..len {
        while !deque.is_empty() && s_mer_hashes[&deque[deque.len() - 1]] > s_mer_hashes[&(i - s + 1)] {
            deque.pop();
        }
        deque.push(i - s + 1);
        if i >= window_size && deque[0] <= i - window_size {
            deque.remove(0);
        }

        // Check for closed syncmer condition
        if i >= window_size - 1 {
            let min_pos = deque[0];
            let kmer_pos = i - window_size + 1;
            if min_pos == kmer_pos || min_pos == kmer_pos + K - S {
                results.push(MinimizerResult {
                    minimizer_hash: s_mer_hashes[&min_pos],
                    kmer_position: kmer_pos,
                    smer_position: min_pos,
                });
                *num_results += 1;
            }
        }
    }
}

pub fn base_to_bits(base: char) -> u8 {
    match base {
        'A' | 'a' => 0,
        'C' | 'c' => 1,
        'G' | 'g' => 2,
        'T' | 't' => 3,
        _ => 0, // Treat unknown as 'A'
    }
}

pub fn complement_base(base: u8) -> u8 {
    3 - base // Complement: A<->T, C<->G
}

pub fn add_minimizer(results: &mut Vec<MinimizerResult>, size: &mut i32, minimizer_hash: u128, kmer_position: usize, smer_position: usize) {
    results.push(MinimizerResult {
        minimizer_hash,
        kmer_position,
        smer_position,
    });
    *size += 1;
}
