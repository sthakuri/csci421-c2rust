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

    let len = key.len();
    let mut chunks = key.chunks_exact(4);
    let tail = key[len - (len % 4)..];

    for chunk in &mut chunks {
        k = u32::from_le_bytes(chunk.try_into().unwrap());
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
    }

    k = 0;

    match len & 3 {
        3 => k ^= (tail[2] as u32) << 16,
        2 => k ^= (tail[1] as u32) << 8,
        1 => k ^= tail[0] as u32,
        _ => {}
    };

    if len & 3 != 0 {
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
    }

    h ^= len as u32;

    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;

    h
}
```

This Rust implementation mirrors the behavior of the C code, including the endianness check and the MurmurHash3 algorithm logic. The `htole32` function is conditionally implemented based on the target's endianness, ensuring that the byte order is correctly adjusted when necessary. The `murmurhash` function processes the input key in chunks of 4 bytes and handles any remaining bytes at the end of the key.