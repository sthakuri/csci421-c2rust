### FILE: src/murmurhash.rs
```rust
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
    for chunk in &mut chunks {
        k = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
    }

    k = 0;
    match key.len() & 3 {
        3 => k ^= (key[chunks.remainder().len() + 2] as u32) << 16,
        2 => k ^= (key[chunks.remainder().len() + 1] as u32) << 8,
        1 => k ^= key[chunks.remainder().len()] as u32,
        _ => {}
    };

    if k != 0 {
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
    }

    h ^= key.len() as u32;

    h = h ^ (h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h ^ (h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h ^ (h >> 16);

    h
}
```

This Rust code implements the `htole32` function conditionally based on the target's endianness and the `murmurhash` function according to the C implementation provided. The `murmurhash` function processes the input key in chunks of 4 bytes, applies the necessary transformations, and handles any remaining bytes at the end.