### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Definitions
fn unmortoner(mut x: u64) -> u32 {
    x &= 0x5555555555555555;
    x |= x >> 001;
    x |= x >> 002;
    x |= x >> 004;
    x |= x >> 010;
    x |= x >> 020;
    x as u32
}

pub fn morton(hi: u32, lo: u32) -> u64 {
    let mut xu = lo as u64;
    let mut yu = hi as u64;
    
    xu |= xu << 020;
    xu &= 0x0000FFFF0000FFFF;
    xu |= xu << 010;
    xu &= 0x00FF00FF00FF00FF;
    xu |= xu << 004;
    xu &= 0x0F0F0F0F0F0F0F0F;
    xu |= xu << 002;
    xu &= 0x3333333333333333;
    xu |= xu << 001;
    xu &= 0x5555555555555555;
    
    yu |= yu << 020;
    yu &= 0x0000FFFF0000FFFF;
    yu |= yu << 010;
    yu &= 0x00FF00FF00FF00FF;
    yu |= yu << 004;
    yu &= 0x0F0F0F0F0F0F0F0F;
    yu |= yu << 002;
    yu &= 0x3333333333333333;
    yu |= yu << 001;
    yu &= 0x5555555555555555;
    
    xu | (yu << 1)
}

impl Morton {
    pub fn unmorton(z: u64) -> Self {
        Self {
            hi: unmortoner(z),
            lo: unmortoner(z >> 1),
        }
    }
}
```