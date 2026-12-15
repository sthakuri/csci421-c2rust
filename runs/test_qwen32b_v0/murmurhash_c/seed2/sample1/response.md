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
    let len = key.len();
    let mut k = 0;

    // Process each 4-byte chunk of the key
    let mut i = 0;
    while i + 4 <= len {
        k = u32::from_le_bytes([key[i], key[i + 1], key[i + 2], key[i + 3]]);
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
        i += 4;
    }

    // Process the remaining bytes
    k = 0;
    match len & 3 {
        3 => k ^= (key[i + 2] as u32) << 16,
        2 => k ^= (key[i + 1] as u32) << 8,
        1 => k ^= key[i] as u32,
        _ => {}
    }
    if len & 3 != 0 {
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

This Rust implementation of the `murmurhash` function follows the logic of the original C code closely, ensuring that the behavior is identical. The `htole32` function is conditionally compiled to handle endianness conversion only when necessary, similar to the C code's use of `#if __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__`.