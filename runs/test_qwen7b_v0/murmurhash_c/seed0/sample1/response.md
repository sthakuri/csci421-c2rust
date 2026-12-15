### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

fn htole32(v: u32) -> u32 {
    #[cfg(target_endian = "big")]
    {
        (v >> 24) | ((v >> 8) & 0xff00) | ((v << 8) & 0xff0000) | (v << 24)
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

    let len = key.len();
    let num_chunks = len / std::mem::size_of::<u32>();
    let tail_start = num_chunks * std::mem::size_of::<u32>();

    // Process all complete chunks of 4 bytes
    for i in 0..num_chunks {
        k = u32::from_le_bytes([key[tail_start + i * 4],
                                key[tail_start + i * 4 + 1],
                                key[tail_start + i * 4 + 2],
                                key[tail_start + i * 4 + 3]]);
        
        k *= C1;
        k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
        k *= C2;

        h ^= k;
        h = (h.rotate_left(R2)) | (h.rotate_right(32 - R2));
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    // Process the remaining bytes
    k = 0;
    match len & 3 {
        3 => {
            k |= (key[tail_start + len - 3]) as u32 << 16,
        },
        2 => {
            k |= (key[tail_start + len - 2]) as u32 << 8,
        },
        1 => {
            k |= key[tail_start + len - 1] as u32,
        },
        _ => {}
    }

    if len > 0 {
        k *= C1;
        k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
        k *= C2;
        h ^= k;
    }

    h ^= len as u32;

    h = h.rotate_left(16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h.rotate_left(13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h.rotate_left(16);

    h
}
```

This Rust implementation follows the same logic as the provided C code, ensuring it adheres to the MurmurHash3 algorithm. It includes handling for both big-endian and little-endian systems and processes the input data in chunks of 4 bytes followed by any remaining bytes. The resulting hash value is computed according to the specified constants and operations.