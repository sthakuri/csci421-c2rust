### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Declarations

/// Deinterleaves bits.
pub fn unmortoner(x: u64) -> u32 {
    let mut x = x & 0x5555555555555555;
    x = (x | x >> 1) & 0x3333333333333333;
    x = (x | x >> 2) & 0x0f0f0f0f0f0f0f0f;
    x = (x | x >> 4) & 0x00ff00ff00ff00ff;
    x = (x | x >> 10) & 0x0000ffff0000ffff;
    x = (x | x >> 20) & 0x00000000ffffffff;
    x as u32
}

/// Interleaves bits.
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

    xu | (yu << 1)
}

/// Deinterleaves bits.
pub fn unmorton(z: u64) -> Morton {
    Morton {
        hi: unmortoner(z),
        lo: unmortoner(z >> 1),
    }
}
```

This Rust code implements the same logic as the provided C code, ensuring that the `morton` and `unmortoner` functions behave identically. The `Morton` struct and function signatures are kept as per the original interface.