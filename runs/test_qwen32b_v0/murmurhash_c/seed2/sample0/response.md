### FILE: src/murmurhash.rs
```rust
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

    let mut chunks = key.chunks_exact(4);
    for chunk in &mut chunks {
        k = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h = h ^ k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
    }

    let tail = chunks.remainder();
    k = 0;
    match tail.len() {
        3 => k ^= (tail[2] as u32) << 16,
        _ => {}
    }
    match tail.len() >= 2 {
        true => k ^= (tail[1] as u32) << 8,
        _ => {}
    }
    match tail.len() >= 1 {
        true => k ^= tail[0] as u32,
        _ => {}
    }
    if tail.len() > 0 {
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

This Rust code implements the `htole32` function and the `murmurhash` function to behave exactly as their C counterparts. The `htole32` function uses Rust's `to_le` method to convert a `u32` to little-endian format. The `murmurhash` function processes the input key in chunks of four bytes, applies the necessary transformations, and handles the remaining bytes at the end.