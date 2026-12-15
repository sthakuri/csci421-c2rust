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

    let len = key.len() as u32;
    let mut h = seed ^ (N * len);

    let mut i = 0;
    let l = len / 4;

    let chunks = unsafe { key.as_ptr().cast::<u32>().add(l as isize).as_ref() };
    let tail = unsafe { key.as_ptr().add((l * 4) as usize) };

    if let Some(chunk) = chunks {
        for _ in 0..l {
            let mut k = *chunk;
            k = htole32(k) * C1;
            k = ((k.rotate_left(R1)) as u64 | (k.rotate_right(32 - R1))) as u32 * C2;
            h ^= k;
            h = ((h.rotate_left(R2)) as u64 | (h.rotate_right(32 - R2))) as u32 * M + N;
        }
    }

    let mut k = 0;
    match len & 3 {
        3 => {
            k ^= (tail[2] as u32) << 16;
        },
        2 => {
            k ^= (tail[1] as u32) << 8;
        },
        1 => {
            k ^= tail[0] as u32;
        },
        _ => {}
    }

    if k != 0 {
        k *= C1;
        k = ((k.rotate_left(R1)) as u64 | (k.rotate_right(32 - R1))) as u32 * C2;
        h ^= k;
    }

    h ^= len;
    h ^= h.rotate_right(16);
    h *= 0x85ebca6b;
    h ^= h.rotate_right(13);
    h *= 0xc2b2ae35;
    h ^= h.rotate_right(16);

    h
}
```