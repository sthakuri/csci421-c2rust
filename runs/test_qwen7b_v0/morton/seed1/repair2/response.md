It seems I mistakenly made the `unmortoner` function private instead of public. Let's fix that and ensure all public items match the C interface exactly. Here is the corrected version:

### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Definitions
pub fn unmortoner(x: u64) -> u32 {
    let mut result = x as u32 & 0x55555555;
    result |= result >> 1;
    result |= result >> 2;
    result |= result >> 4;
    result |= result >> 8;
    result |= result >> 16;
    result
}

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

    xu | (yu << 1)
}

impl Morton {
    pub fn new() -> Self {
        Morton { lo: 0, hi: 0 }
    }

    pub fn from_bits(hi: u32, lo: u32) -> Self {
        Morton { lo, hi }
    }

    pub fn bits(&self) -> (u32, u32) {
        (self.lo, self.hi)
    }
}

pub fn unmorton(z: u64) -> Morton {
    let hi = unmortoner(z);
    let lo = unmortoner(z >> 1);
    Morton::from_bits(hi, lo)
}
```

This should now compile without errors and match the C interface exactly.