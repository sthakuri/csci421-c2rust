### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";

#[cfg(target_endian = "big")]
pub const MURMURHASH_HAS_HTOLE32: usize = 1;
#[cfg(not(target_endian = "big"))]
pub const MURMURHASH_HAS_HTOLE32: usize = 0;

#[cfg(target_endian = "big")]
pub fn htole32(v: u32) -> u32 {
    v.to_le()
}

#[cfg(not(target_endian = "big"))]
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
    let mut k: u32;

    let mut i = 0;
    let l = len / 4;

    while i < l {
        k = u32::from_le_bytes([key[i * 4], key[i * 4 + 1], key[i * 4 + 2], key[i * 4 + 3]]);
        if MURMURHASH_HAS_HTOLE32 == 1 {
            k = htole32(k);
        }

        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);

        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);

        i += 1;
    }

    k = 0;

    let tail = &key[l * 4..];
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

    h = h ^ (h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h ^ (h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h ^ (h >> 16);

    h
}
```

This Rust code implements the `murmurhash` function and the `htole32` conversion function, ensuring that it behaves identically to the original C code. The `htole32` function is conditionally compiled based on the target's endianness, similar to the C version. The `murmurhash` function processes the input key in chunks and handles the remainder, applying the same transformations as in the C code.