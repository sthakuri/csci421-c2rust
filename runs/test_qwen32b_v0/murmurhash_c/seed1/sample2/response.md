### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";

#[cfg(target_endian = "big")]
pub const MURMURHASH_HAS_HTOLE32: usize = 1;
#[cfg(not(target_endian = "big"))]
pub const MURMURHASH_HAS_HTOLE32: usize = 0;

pub fn htole32(v: u32) -> u32 {
    #[cfg(target_endian = "big")]
    {
        (v >> 24) | ((v >> 8) & 0xff00) | ((v << 8) & 0xff0000) | (v << 24)
    }
    #[cfg(not(target_endian = "big"))]
    {
        v
    }
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    let c1: u32 = 0xcc9e2d51;
    let c2: u32 = 0x1b873593;
    let r1: u32 = 15;
    let r2: u32 = 13;
    let m: u32 = 5;
    let n: u32 = 0xe6546b64;
    let mut h: u32 = seed;
    let len: u32 = key.len() as u32;

    let mut i = 0;
    while i + 4 <= len {
        let mut k = u32::from_le_bytes([key[i as usize], key[i as usize + 1], key[i as usize + 2], key[i as usize + 3]]);
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
        i += 4;
    }

    let mut k: u32 = 0;
    match len & 3 {
        3 => k ^= (key[i as usize + 2] as u32) << 16,
        2 => k ^= (key[i as usize + 1] as u32) << 8,
        1 => k ^= key[i as usize] as u32,
        _ => {}
    }
    if len & 3 != 0 {
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
    }

    h ^= len;
    h = h ^ (h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h ^ (h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h ^ (h >> 16);

    h
}
```

This Rust translation of the C project maintains the interface as specified and implements the functionality without using `unsafe`. It includes the `htole32` function to handle endianness conversion and the `murmurhash` function to compute the hash. The code uses Rust's standard library features to ensure safety and efficiency.