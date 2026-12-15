It looks like the `unmortoner` function was intended to be public but wasn't marked as such. I'll make sure it's declared as `pub`.

### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Definitions
pub fn unmortoner(mut x: u64) -> u32 {
    x &= 0x5555555555555555;
    x = (x | x >> 001) & 0x3333333333333333;
    x = (x | x >> 002) & 0x0F0F0F0F0F0F0F0F;
    x = (x | x >> 004) & 0x00FF00FF00FF00FF;
    x = (x | x >> 010) & 0x0000FFFF0000FFFF;
    x = (x | x >> 020) & 0x00000000FFFFFFFF;
    x as u32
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
    
    xu | (yu << 1)
}

impl Morton {
    pub fn new(lo: u32, hi: u32) -> Self {
        Morton { lo, hi }
    }

    pub fn unmorton(&self) -> (u32, u32) {
        let hi = unmortoner((self.hi as u64) | ((self.lo as u64) << 1));
        let lo = unmortoner((self.lo as u64) >> 1);
        (hi, lo)
    }
}
```

This should fix the visibility issue and allow the `unmortoner` function to be used in other parts of your program.