### FILE: src/morton.rs

```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

impl Morton {
    // Constructor function
    pub fn new() -> Self {
        Morton { lo: 0, hi: 0 }
    }

    // Implement the unmorton function
    pub fn unmorton(z: u64) -> Self {
        let hi = unmortoner(z);
        let lo = unmortoner(z >> 1);
        Morton { lo, hi }
    }

    // Implement the morton function
    pub fn morton(hi: u32, lo: u32) -> u64 {
        #[cfg(target_feature = "bmi2")]
        {
            let hi_pdep = _pdep_u64(hi as u64, 0x5555555555555555);
            let lo_pdep = _pdep_u64(lo as u64, 0xAAAAAAAAAAAAAAAA);
            hi_pdep | lo_pdep
        }
        #[cfg(not(target_feature = "bmi2"))]
        {
            let mut xu = lo as u64;
            let mut yu = hi as u64;
            xu = (xu | xu << 020) & 0x0000FFFF0000FFFF;
            xu = (xu | xu << 010) & 0x00FF00FF00FF00FF;
            xu = (xu | xu << 004) & 0x0F0F0F0F0F0F0F0F;
            xu = (xu | xu << 002) & 0x3333333333333333;
            xu = (xu | xu << 001) & 0x5555555555555555;
            yu = (yu | yu << 020) & 0x0000FFFF0000FFFF;
            yu = (yu | yu << 010) & 0x00FF00FF00FF00FF;
            yu = (yu | yu << 004) & 0x0F0F0F0F0F0F0F0F;
            yu = (yu | yu << 002) & 0x3333333333333333;
            yu = (yu | yu << 001) & 0x5555555555555555;
            xu | yu << 1
        }
    }
}

// Helper function to unmortoner
fn unmortoner(x: u64) -> u32 {
    let mut x = x & 0x5555555555555555;
    x = (x | x >> 001) & 0x3333333333333333;
    x = (x | x >> 002) & 0x0F0F0F0F0F0F0F0F;
    x = (x | x >> 004) & 0x00FF00FF00FF00FF;
    x = (x | x >> 010) & 0x0000FFFF0000FFFF;
    x = (x | x >> 020) & 0x00000000FFFFFFFF;
    x as u32
}
```

This Rust implementation translates the C code for interleave and deinterleave operations using bitwise manipulation. The `morton` function interleaves two 32-bit integers, and the `unmortoner` function deinterleaves a single 64-bit integer into two 32-bit integers. The implementation uses conditional compilation to utilize BMI2 instructions if available, otherwise it falls back to a pure Rust implementation.