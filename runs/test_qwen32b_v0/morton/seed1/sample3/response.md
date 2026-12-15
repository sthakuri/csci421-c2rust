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
    x = (x | x >> 8) & 0x0000ffff0000ffff;
    x = (x | x >> 16) & 0x00000000ffffffff;
    x as u32
}

pub fn morton(hi: u32, lo: u32) -> u64 {
    let mut xu = lo as u64;
    let mut yu = hi as u64;
    
    xu = (xu | xu << 20) & 0x0000ffff0000ffff;
    xu = (xu | xu << 10) & 0x00ff00ff00ff00ff;
    xu = (xu | xu << 4) & 0x0f0f0f0f0f0f0f0f;
    xu = (xu | xu << 2) & 0x3333333333333333;
    xu = (xu | xu << 1) & 0x5555555555555555;
    
    yu = (yu | yu << 20) & 0x0000ffff0000ffff;
    yu = (yu | yu << 10) & 0x00ff00ff00ff00ff;
    yu = (yu | yu << 4) & 0x0f0f0f0f0f0f0f0f;
    yu = (yu | yu << 2) & 0x3333333333333333;
    yu = (yu | yu << 1) & 0x5555555555555555;
    
    xu | yu << 1
}

pub fn unmorton(z: u64) -> Morton {
    let lo = unmortoner(z);
    let hi = unmortoner(z >> 1);
    Morton { lo, hi }
}
```

This Rust code replicates the behavior of the C code you provided. The `morton` function interleaves the bits of two `u32` integers, and the `unmortoner` function deinterleaves the bits of a single `u64` integer. The `unmorton` function uses `unmortoner` to extract the lower and higher 32-bit components from the deinterleaved `u64` value.