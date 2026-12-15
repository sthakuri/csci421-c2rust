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

impl Morton {
    pub fn from_morton(z: u64) -> Self {
        let hi = unmortoner(z);
        let lo = unmortoner(z >> 1);
        Morton { hi, lo }
    }
}
```

This Rust code provides the same functionality as the original C code, implementing the Morton encoding and decoding without using unsafe operations. The `unmortoner` function deinterleaves the bits, while the `morton` function interleaves them. The `Morton::from_morton` method is added to create a `Morton` struct from a morton-encoded value, similar to the `unmorton` function in C.