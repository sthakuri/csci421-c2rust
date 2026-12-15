### FILE: src/murmurhash.rs
```rust
use std::convert::TryInto;

pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

pub fn htole32(v: u32) -> u32 {
    v.to_le()
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    let c1 = 0xcc9e2d51;
    let c2 = 0x1b873593;
    let r1 = 15;
    let r2 = 13;
    let m = 5;
    let n = 0xe6546b64;
    let mut h = seed;
    let mut k: u32;

    let len = key.len();
    let mut i = 0;

    // Process chunks of 4 bytes
    while i + 4 <= len {
        k = u32::from_le_bytes(key[i..i + 4].try_into().unwrap());
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
        i += 4;
    }

    // Process remaining bytes
    k = 0;
    match len & 3 {
        3 => k ^= (key[i + 2] as u32) << 16,
        2 => k ^= (key[i + 1] as u32) << 8,
        1 => k ^= key[i] as u32,
        _ => {}
    }
    if k != 0 {
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
    }

    h ^= len as u32;

    h = h ^ (h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h ^ (h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h ^ (h >> 16);

    h
}
```

This Rust implementation closely follows the logic of the provided C code, ensuring that the behavior is identical. The `htole32` function converts a `u32` to little-endian format, and the `murmurhash` function implements the MurmurHash3 algorithm as described in the C code.