### FILE: src/morton.rs

```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

impl Morton {
    // Constructor for Morton struct
    pub fn new(lo: u32, hi: u32) -> Self {
        Morton { lo, hi }
    }

    // Deinterleaves bits from a single u64 value
    pub fn unmorton(z: u64) -> Self {
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("bmi2") {
            let hi = unsafe { _pext_u64(z, 0x5555555555555555) };
            let lo = unsafe { _pext_u64(z, 0xAAAAAAAAAAAAAAAA) };
            return Morton::new(lo as u32, hi as u32);
        }

        let hi = unmortoner(z);
        let lo = unmortoner(z >> 1);
        Morton::new(lo, hi)
    }
}

// Interleaves bits from two u32 values
pub fn morton(hi: u32, lo: u32) -> u64 {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("bmi2") {
        let result = unsafe {
            _pdep_u64(lo as u64, 0x5555555555555555)
                | _pdep_u64(hi as u64, 0xAAAAAAAAAAAAAAAA)
        };
        return result;
    }

    let mut xu = lo as u64;
    let mut yu = hi as u64;

    xu = (xu | xu << 20) & 0x0000FFFF0000FFFF;
    xu = (xu | xu << 10) & 0x00FF00FF00FF00FF;
    xu = (xu | xu << 4) & 0x0F0F0F0F0F0F0F0F;
    xu = (xu | xu << 2) & 0x3333333333333333;
    xu = (xu | xu << 1) & 0x5555555555555555;

    yu = (yu | yu << 20) & 0x0000FFFF0000FFFF;
    yu = (yu | yu << 10) & 0x00FF00FF00FF00FF;
    yu = (yu | yu << 4) & 0x0F0F0F0F0F0F0F0F;
    yu = (yu | yu << 2) & 0x3333333333333333;
    yu = (yu | yu << 1) & 0x5555555555555555;

    xu | yu << 1
}

// Helper function to unmortoner
fn unmortoner(x: u64) -> u32 {
    let mut x = x & 0x5555555555555555;
    x = (x | x >> 1) & 0x3333333333333333;
    x = (x | x >> 2) & 0x0F0F0F0F0F0F0F0F;
    x = (x | x >> 4) & 0x00FF00FF00FF00FF;
    x = (x | x >> 8) & 0x0000FFFF0000FFFF;
    x = (x | x >> 16) & 0x00000000FFFFFFFF;
    x as u32
}
```

This Rust implementation matches the behavior of the provided C code. It uses conditional compilation to check for BMI2 support and falls back to a pure bit manipulation approach if BMI2 instructions are not available. The `Morton` struct is implemented with methods for creating instances and unmortoning. The `morton` function interleaves bits from two `u32` values, and the `unmortoner` function deinterleaves bits from a single `u64` value.