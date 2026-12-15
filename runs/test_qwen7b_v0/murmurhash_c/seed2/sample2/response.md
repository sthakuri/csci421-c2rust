### FILE: src/murmurhash.rs

```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

fn htole32(v: u32) -> u32 {
    #[cfg(target_endian = "big")]
    let v = (
        ((v & 0xFF000000) >> 24) |
        ((v & 0x00FF0000) >> 8)  |
        ((v & 0x0000FF00) << 8)  |
        ((v & 0x000000FF) << 24)
    );

    v
}

fn murmurhash(key: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e2d51;
    const C2: u32 = 0x1b873593;
    const R1: u32 = 15;
    const R2: u32 = 13;
    const M: u32 = 5;
    const N: u32 = 0xe6546b64;

    let mut h = seed;
    let mut k = 0;
    let mut d = key.as_ptr() as *const u8;
    let l = key.len() / 4;

    unsafe {
        let chunks = d.add(l * 4) as *const u32;
        let tail = d.add(l * 4) as *const u8;

        for i in 0..l {
            k = *chunks.offset(i as isize);
            if MURMURHASH_HAS_HTOLE32 == 1 {
                k = htole32(k);
            }

            k *= C1;
            k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
            k *= C2;

            h ^= k;
            h = (h.rotate_left(R2)) | (h.rotate_right(32 - R2));
            h = h.wrapping_mul(M).wrapping_add(N);
        }

        match key.len() & 3 {
            3 => {
                k ^= u32::from(*tail.add(2)) << 16;
            },
            2 => {
                k ^= u32::from(*tail.add(1)) << 8;
            },
            1 => {
                k ^= u32::from(*tail.add(0));
                k *= C1;
                k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
                k *= C2;
            },
            _ => {}
        }

        h ^= key.len() as u32;
        h = h ^ (h >> 16);
        h = h.wrapping_mul(0x85ebca6b);
        h = h ^ (h >> 13);
        h = h.wrapping_mul(0xc2b2ae35);
        h = h ^ (h >> 16);
    }

    h
}
```

This Rust implementation translates the C code into idiomatic Rust, adhering to the rules specified. It uses Rust's `rotate_left` and `rotate_right` methods for the bitwise rotations and `wrapping_mul` for multiplication to ensure overflow handling consistent with the C code. The `htole32` function is implemented conditionally based on the target endianness.