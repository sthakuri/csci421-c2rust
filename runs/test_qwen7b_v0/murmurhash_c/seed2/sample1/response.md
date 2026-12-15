### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

#[cfg(target_endian = "big")]
fn htole32(value: u32) -> u32 {
    let b0 = (value >> 24) & 0xFF;
    let b1 = (value >> 16) & 0xFF;
    let b2 = (value >> 8) & 0xFF;
    let b3 = value & 0xFF;
    (b0 << 24) | (b1 << 16) | (b2 << 8) | b3
}

#[cfg(not(target_endian = "big"))]
fn htole32(value: u32) -> u32 {
    value
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xCC9E2D51;
    const C2: u32 = 0x1B873593;
    const R1: u32 = 15;
    const R2: u32 = 13;
    const M: u32 = 5;
    const N: u32 = 0xE6546B64;

    let mut h: u32 = seed;
    let mut k: u32 = 0;
    let mut d: &[u8] = key;
    let mut chunks: &[u32] = &[];
    let mut tail: &[u8] = &[];
    let mut i: isize = 0;
    let l: usize = key.len() / 4;

    h = seed;

    chunks = unsafe { std::slice::from_raw_parts(d.as_ptr() as *const u32, l) };
    tail = &key[key.len() - (key.len() % 4)..];

    for i in -(l as isize)..0 {
        k = if cfg!(target_endian = "big") {
            htole32(chunks[i as usize])
        } else {
            chunks[i as usize]
        };

        k = k.wrapping_mul(C1);
        k = (k.rotate_left(R1)).wrapping_add(k.rotate_right(32 - R1));
        k = k.wrapping_mul(C2);

        h ^= k;
        h = (h.rotate_left(R2)).wrapping_add(h.rotate_right(32 - R2));
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    k = 0;

    match key.len() % 4 {
        3 => {
            k ^= ((tail[2] as u32) << 16);
        }
        2 => {
            k ^= ((tail[1] as u32) << 8);
        }
        1 => {
            k ^= (tail[0] as u32);
        }
        _ => {}
    }

    k = k.wrapping_mul(C1);
    k = (k.rotate_left(R1)).wrapping_add(k.rotate_right(32 - R1));
    k = k.wrapping_mul(C2);
    h ^= k;

    h ^= key.len() as u32;

    h = h ^ (h >> 16);
    h = h.wrapping_mul(0x85EBCA6B);
    h = h ^ (h >> 13);
    h = h.wrapping_mul(0xC2B2AE35);
    h = h ^ (h >> 16);

    h
}
```

This Rust implementation follows the same logic as the provided C code, including handling endianness and implementing the MurmurHash3 algorithm. The `htole32` function ensures that the hash values are correctly converted based on the system's endianness.