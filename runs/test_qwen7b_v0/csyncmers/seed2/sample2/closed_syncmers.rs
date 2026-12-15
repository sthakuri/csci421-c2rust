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
    if len < k {
        eprintln!("Sequence length is less than K");
        return;
    }

    let len = len as usize;
    let k = k as usize;
    let s = s as usize;

    let mut s_mer_hashes: HashMap<usize, u128> = HashMap::new();
    let mut results: Vec<MinimizerResult> = Vec::new();
    let mut num_results = 0;

    let mask = ((1u128 << (2 * s)) - 1) << (2 * (s - 1));

    for i in 0..len {
        let base = base_to_bits(sequence_input.chars().nth(i).unwrap());
        let mut hash_fwd = (results.last().map_or(0, |r| r.minimizer_hash) << 2) | base;
        let comp_base = complement_base(base);
        let mut hash_rev = (results.last().map_or(0, |r| r.minimizer_hash) >> 2) | ((comp_base as u128) << (2 * (s - 1)));

        if i >= s - 1 {
            let s_mer_pos = i - s + 1;
            let canonical_hash = if hash_fwd < hash_rev { hash_fwd } else { hash_rev };
            s_mer_hashes.insert(s_mer_pos, canonical_hash);
        }
    }

    let window_size = k - s + 1;

    for (&s_mer_pos, &minimizer_hash) in s_mer_hashes.iter() {
        if results.is_empty() || s_mer_pos != results.last().unwrap().smer_position {
            results.push(MinimizerResult {
                minimizer_hash,
                kmer_position: s_mer_pos,
                smer_position,
            });
            num_results += 1;
        }
    }

    *results = results.into_iter().filter(|r| r.smer_position == s_mer_hashes.keys().next().unwrap()).collect();
    *num_results = results.len() as i32;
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
    3 - base
}

pub fn add_minimizer(results: &mut Vec<MinimizerResult>, size: &mut i32, minimizer_hash: u128, kmer_position: usize, smer_position: usize) {
    results.push(MinimizerResult {
        minimizer_hash,
        kmer_position,
        smer_position,
    });
    *size += 1;
}
