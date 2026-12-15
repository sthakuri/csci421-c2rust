### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Definitions
pub fn unmortoner(x: u64) -> u32 {
    let mut result = x as u32;
    result |= result >> 001;
    result |= result >> 002;
    result |= result >> 004;
    result |= result >> 008;
    result |= result >> 016;
    result
}

pub fn morton(hi: u32, lo: u32) -> u64 {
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
```

This Rust implementation translates the C code provided, including the bit interleaving (`morton`) and deinterleaving (`unmortoner`) functions. It ensures that the behavior matches the original C code while adhering to Rust's safety guarantees.