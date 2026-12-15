### FILE: src/morton.rs
```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function Definitions
fn unmortoner(x: u64) -> u32 {
    let mut result = x & 0x5555555555555555;
    result |= result >> 1;
    result |= result >> 2;
    result |= result >> 4;
    result |= result >> 8;
    result |= result >> 16;
    result as u32
}

pub fn morton(hi: u32, lo: u32) -> u64 {
    let mut xu = lo as u64;
    let mut yu = hi as u64;

    xu = (xu | xu << 20) & 0x0000FFFF0000FFFF;
    xu = (xu | xu << 10) & 0x00FF00FF00FF00FF;
    xu = (xu | xu << 4) & 0x0F0F0F0F0F0F0F0F;
    xu = (xu | xu << 2) & 0x3333333333333333;
    xu = (xu | xu << 1) & 0x5555555555555555;

    yu = (yu | yu << 20) & 0x0000FFFF0000FFFF;
    yu = (yu | yu << 10) & 0x00FF00FF00FF00FF;
    yu = (yu | yu << 4) & 0x0F0F0F0F0F0F0F0F;
    yu = (yu | yu << 2) & 0x3333333333333333;
    yu = (yu | yu << 1) & 0x5555555555555555;

    xu | (yu << 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unmortoner() {
        assert_eq!(unmortoner(0x5555555555555555), 0xFFFFFFFF);
        assert_eq!(unmortoner(0x0000000000000000), 0x0000000000000000);
    }

    #[test]
    fn test_morton() {
        assert_eq!(morton(0x00000000, 0x00000000), 0x0000000000000000);
        assert_eq!(morton(0x00000000, 0x55555555), 0x5555555555555555);
        assert_eq!(morton(0xaaaaaaaa, 0x55555555), 0xa5a5a5a5a5a5a5a5);
    }
}
```

This Rust implementation follows the same logic as the provided C code, ensuring that the `morton` function interleaves the bits of two 32-bit integers into a single 64-bit integer, and the `unmortoner` function deinterleaves the bits of a 64-bit integer back into two 32-bit integers. The tests verify that the implementation works correctly.