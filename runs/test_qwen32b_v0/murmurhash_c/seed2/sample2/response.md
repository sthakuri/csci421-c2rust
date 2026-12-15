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
    const C1: u32 = 0xcc9e2d51;
    const C2: u32 = 0x1b873593;
    const R1: u32 = 15;
    const R2: u32 = 13;
    const M: u32 = 5;
    const N: u32 = 0xe6546b64;

    let mut h = seed;
    let mut i = 0;
    let len = key.len();
    let num_chunks = len / 4;

    // Process each 4-byte chunk
    while i < num_chunks {
        let mut k = u32::from_le_bytes(key[i * 4..i * 4 + 4].try_into().unwrap());
        k = htole32(k);
        k = k.wrapping_mul(C1);
        k = k.rotate_left(R1);
        k = k.wrapping_mul(C2);
        h = h ^ k;
        h = h.rotate_left(R2);
        h = h.wrapping_mul(M).wrapping_add(N);
        i += 1;
    }

    // Process the remaining bytes
    let mut k = 0;
    let start = num_chunks * 4;
    match len & 3 {
        3 => k ^= (key[start + 2] as u32) << 16,
        2 => k ^= (key[start + 1] as u32) << 8,
        1 => k ^= key[start] as u32,
        _ => {}
    };
    k = k.wrapping_mul(C1);
    k = k.rotate_left(R1);
    k = k.wrapping_mul(C2);
    h ^= k;

    // Finalization mix
    h ^= len as u32;
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;

    h
}
```

This Rust code mirrors the behavior of the C implementation of the MurmurHash3 algorithm. It includes the `htole32` function, which converts a 32-bit unsigned integer to little-endian format if necessary, and the `murmurhash` function, which computes the hash of a given byte slice using a specified seed. The code uses Rust's standard library features to ensure safety and correctness without resorting to unsafe operations.