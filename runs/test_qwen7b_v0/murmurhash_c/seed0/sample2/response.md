### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

#[cfg(target_endian = "big")]
fn htole32(v: u32) -> u32 {
    v.swap_bytes()
}

#[cfg(target_endian = "little")]
fn htole32(v: u32) -> u32 {
    v
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e2d51;
    const C2: u32 = 0x1b873593;
    const R1: u32 = 15;
    const R2: u32 = 13;
    const M: u32 = 5;
    const N: u32 = 0xe6546b64;

    let mut h: u32 = seed;
    let mut k: u32;
    let l = key.len() / 4;
    let mut chunks = key.chunks_exact(4).map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()));
    let tail = &key[key.len() - key.len() % 4..];

    for chunk in chunks {
        k = chunk;
        k = k.wrapping_mul(C1);
        k = rotate_left(k, R1).wrapping_add(k);
        k = k.wrapping_mul(C2);

        h ^= k;
        h = rotate_left(h, R2).wrapping_add(h);
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    k = 0;

    match tail.len() {
        3 => {
            k |= u32::from(tail[2]) << 16;
        },
        2 => {
            k |= u32::from(tail[1]) << 8;
        },
        1 => {
            k |= u32::from(tail[0]);
        },
        _ => {}
    }

    k = k.wrapping_mul(C1);
    k = rotate_left(k, R1).wrapping_add(k);
    k = k.wrapping_mul(C2);
    h ^= k;

    h ^= key.len() as u32;

    h = h.wrapping_sub(h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h.wrapping_sub(h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h.wrapping_sub(h >> 16);

    h
}

fn rotate_left(x: u32, bits: u32) -> u32 {
    x.rotate_left(bits)
}
```

This Rust implementation follows the logic of the provided C code closely, ensuring that all operations are performed safely without using `unsafe`. The `htole32` function adjusts the endianness based on the target architecture, and the `murmurhash` function computes the MurmurHash3 hash value. The helper function `rotate_left` is used to perform the bit rotation operation required by the MurmurHash3 algorithm.