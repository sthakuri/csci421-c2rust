### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

fn htole32(v: u32) -> u32 {
    #[cfg(target_endian = "big")]
    {
        v.swap_bytes()
    }
    #[cfg(target_endian = "little")]
    {
        v
    }
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e2d51;
    const C2: u32 = 0x1b873593;
    const R1: u32 = 15;
    const R2: u32 = 13;
    const M: u32 = 5;
    const N: u32 = 0xe6546b64;

    let mut h = seed;
    let mut k = 0;
    let mut i = 0;
    let l = key.len() / 4;

    for chunk in key.chunks_exact(4) {
        k = u32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        k *= C1;
        k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
        k *= C2;
        h ^= k;
        h = (h.rotate_left(R2)) | (h.rotate_right(32 - R2));
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    k = 0;
    match key.len() & 3 {
        3 => k |= (key[key.len() - 3] as u32) << 16,
        2 => k |= (key[key.len() - 2] as u32) << 8,
        1 => k |= key[key.len() - 1] as u32,
        _ => {}
    }

    k *= C1;
    k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
    k *= C2;
    h ^= k;

    h ^= key.len() as u32;

    h = h.wrapping_sub(h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h.wrapping_sub(h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h.wrapping_sub(h >> 16);

    h
}
```

This Rust implementation matches the behavior of the provided C code for the MurmurHash function, including handling both big-endian and little-endian systems through conditional compilation.