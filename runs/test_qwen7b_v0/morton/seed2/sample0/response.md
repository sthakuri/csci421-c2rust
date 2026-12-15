```rust
// Define the Morton struct
pub struct Morton {
    pub lo: u32,
    pub hi: u32,
}

// Function implementations
fn unmortoner(mut x: u64) -> u32 {
    x &= 0x5555555555555555;
    x |= x >> 1;
    x |= x >> 2;
    x |= x >> 4;
    x |= x >> 8;
    x |= x >> 16;
    (x & 0x3333333333333333) * 0x0505050505050505 >> 32
}

pub fn morton(hi: u32, lo: u32) -> u64 {
    let mut xu = lo as u64;
    let mut yu = hi as u64;

    xu |= xu << 20;
    xu &= 0x0000ffff0000ffff;
    xu |= xu << 10;
    xu &= 0x00ff00ff00ff00ff;
    xu |= xu << 4;
    xu &= 0x0f0f0f0f0f0f0f0f;
    xu |= xu << 2;
    xu &= 0x3333333333333333;
    xu |= xu << 1;
    xu &= 0x5555555555555555;

    yu |= yu << 20;
    yu &= 0x0000ffff0000ffff;
    yu |= yu << 10;
    yu &= 0x00ff00ff00ff00ff;
    yu |= yu << 4;
    yu &= 0x0f0f0f0f0f0f0f0f;
    yu |= yu << 2;
    yu &= 0x3333333333333333;
    yu |= yu << 1;
    yu &= 0x5555555555555555;

    xu | yu << 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_morton() {
        assert_eq!(morton(0b1100, 0b0011), 0b10100101);
    }

    #[test]
    fn test_unmortoner() {
        assert_eq!(unmortoner(0b10100101), 0b11000011);
    }
}
```

### FILE: src/lib.rs
```rust
pub mod morton;
```