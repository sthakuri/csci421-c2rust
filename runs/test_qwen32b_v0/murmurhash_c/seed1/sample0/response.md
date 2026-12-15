### FILE: src/murmurhash.rs
```rust
use std::convert::TryInto;

pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

#[cfg(target_endian = "big")]
pub fn htole32(v: u32) -> u32 {
    v.to_le()
}

#[cfg(target_endian = "little")]
pub fn htole32(v: u32) -> u32 {
    v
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

    let mut chunks = key.chunks_exact(4);
    for chunk in chunks.by_ref() {
        k = chunk.try_into().map(htole32).unwrap_or(0);

        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);

        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
    }

    let tail = chunks.remainder();
    k = 0;

    match tail.len() {
        3 => k ^= (tail[2] as u32).wrapping_shl(16),
        2 => k ^= (tail[1] as u32).wrapping_shl(8),
        1 => k ^= tail[0] as u32,
        _ => {}
    };

    if tail.len() > 0 {
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
    }

    h ^= key.len() as u32;

    h ^= h.wrapping_shr(16);
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h.wrapping_shr(13);
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h.wrapping_shr(16);

    h
}
```

This Rust implementation mirrors the behavior of the provided C code for the MurmurHash3 algorithm. It includes handling for endianness and correctly processes the key in chunks of four bytes, with special handling for any remaining bytes.