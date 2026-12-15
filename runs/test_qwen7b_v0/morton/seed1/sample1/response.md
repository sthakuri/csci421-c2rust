### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Definitions
impl Morton {
    /// Deinterleaves bits.
    pub fn unmorton(z: u64) -> Self {
        let mut x = z & 0x5555555555555555;
        x |= x >> 1;
        x |= x >> 2;
        x |= x >> 4;
        x |= x >> 8;
        x |= x >> 16;
        x &= 0xFFFFFFFF;

        let hi = x;
        let lo = x >> 1;

        Self { lo: lo as u32, hi: hi as u32 }
    }

    /// Interleaves bits.
    pub fn morton(hi: u32, lo: u32) -> u64 {
        let mut xu = lo as u64;
        let mut yu = hi as u64;

        xu |= xu << 20;
        xu &= 0x0000FFFF0000FFFF;
        xu |= xu << 10;
        xu &= 0x00FF00FF00FF00FF;
        xu |= xu << 4;
        xu &= 0x0F0F0F0F0F0F0F0F;
        xu |= xu << 2;
        xu &= 0x3333333333333333;
        xu |= xu << 1;
        xu &= 0x5555555555555555;

        yu |= yu << 20;
        yu &= 0x0000FFFF0000FFFF;
        yu |= yu << 10;
        yu &= 0x00FF00FF00FF00FF;
        yu |= yu << 4;
        yu &= 0x0F0F0F0F0F0F0F0F;
        yu |= yu << 2;
        yu &= 0x3333333333333333;
        yu |= yu << 1;
        yu &= 0x5555555555555555;

        xu | yu << 1
    }
}
```

This Rust implementation translates the C code for interleaving and deinterleaving bits into idiomatic Rust. It uses bitwise operations to achieve the same functionality as the original C code. The `Morton` struct is used to hold the interleaved values, and the `unmortoner` and `morton` functions perform the required bit manipulation.