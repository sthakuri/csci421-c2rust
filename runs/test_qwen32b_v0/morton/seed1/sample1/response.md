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
    x = (x | x >> 2) & 0x0F0F0F0F0F0F0F0F;
    x = (x | x >> 4) & 0x00FF00FF00FF00FF;
    x = (x | x >> 10) & 0x0000FFFF0000FFFF;
    x = (x | x >> 20) & 0x00000000FFFFFFFF;
    x as u32
}

pub fn morton(hi: u32, lo: u32) -> u64 {
    let mut xu = lo as u64;
    let mut yu = hi as u64;
    xu = (xu | xu << 20) & 0x0000_FFFF_0000_FFFF;
    xu = (xu | xu << 10) & 0x00FF_00FF_00FF_00FF;
    xu = (xu | xu << 4) & 0x0F0F_0F0F_0F0F_0F0F;
    xu = (xu | xu << 2) & 0x3333_3333_3333_3333;
    xu = (xu | xu << 1) & 0x5555_5555_5555_5555;
    yu = (yu | yu << 20) & 0x0000_FFFF_0000_FFFF;
    yu = (yu | yu << 10) & 0x00FF_00FF_00FF_00FF;
    yu = (yu | yu << 4) & 0x0F0F_0F0F_0F0F_0F0F;
    yu = (yu | yu << 2) & 0x3333_3333_3333_3333;
    yu = (yu | yu << 1) & 0x5555_5555_5555_5555;
    xu | yu << 1
}

pub fn unmorton(z: u64) -> Morton {
    let hi = unmortoner(z);
    let lo = unmortoner(z >> 1);
    Morton { lo, hi }
}
```

This Rust code replicates the behavior of the provided C code. The `unmortoner`, `morton`, and `unmorton` functions are implemented using bitwise operations to achieve the same results as the C functions. The `Morton` struct is defined to match the C struct. No unsafe code is used, and only the standard library is utilized.