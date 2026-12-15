### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Declarations
pub fn unmortoner(x: u64) -> u32 {
    let mut x = x & 0x5555555555555555;
    x = (x | x >> 1) & 0x3333333333333333;
    x = (x | x >> 2) & 0x0f0f0f0f0f0f0f0f;
    x = (x | x >> 4) & 0x00ff00ff00ff00ff;
    x = (x | x >> 10) & 0x0000ffff0000ffff;
    x = (x | x >> 20) & 0x00000000ffffffff;
    x as u32
}

pub fn morton(hi: u32, lo: u32) -> u64 {
    let mut xu = lo as u64;
    let mut yu = hi as u64;
    
    xu = (xu | xu << 16) & 0x0000ffff0000ffff;
    xu = (xu | xu << 8) & 0x00ff00ff00ff00ff;
    xu = (xu | xu << 4) & 0x0f0f0f0f0f0f0f0f;
    xu = (xu | xu << 2) & 0x3333333333333333;
    xu = (xu | xu << 1) & 0x5555555555555555;
    
    yu = (yu | yu << 16) & 0x0000ffff0000ffff;
    yu = (yu | yu << 8) & 0x00ff00ff00ff00ff;
    yu = (yu | yu << 4) & 0x0f0f0f0f0f0f0f0f;
    yu = (yu | yu << 2) & 0x3333333333333333;
    yu = (yu | yu << 1) & 0x5555555555555555;
    
    xu | yu << 1
}

pub fn unmorton(z: u64) -> Morton {
    let hi = unmortoner(z);
    let lo = unmortoner(z >> 1);
    Morton { hi, lo }
}
```

This Rust code implements the same functionality as the provided C code. The `unmortoner` function deinterleaves a single 64-bit integer to extract a 32-bit value, and the `morton` function interleaves two 32-bit integers into a single 64-bit integer. The `unmorton` function uses these to deinterleave a 64-bit Morton code back into its original two components.