### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";

// Since Rust's target_endian is always known at compile time,
// we can use it to conditionally compile the htole32 function.
#[cfg(target_endian = "big")]
pub fn htole32(v: u32) -> u32 {
    v.to_le()
}

#[cfg(target_endian = "little")]
pub fn htole32(v: u32) -> u32 {
    v
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    let c1: u32 = 0xcc9e2d51;
    let c2: u32 = 0x1b873593;
    let r1: u32 = 15;
    let r2: u32 = 13;
    let m: u32 = 5;
    let n: u32 = 0xe6546b64;
    let mut h: u32 = seed;
    let mut k: u32;

    let len = key.len();
    let l = len / 4; // chunk length

    // for each 4 byte chunk of `key'
    for i in 0..l {
        // next 4 byte chunk of `key'
        k = htole32(u32::from_le_bytes([key[i * 4], key[i * 4 + 1], key[i * 4 + 2], key[i * 4 + 3]]));

        // encode next 4 byte chunk of `key'
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);

        // append to hash
        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);
    }

    k = 0;

    // remainder
    let tail = &key[l * 4..];
    match len & 3 { // `len % 4'
        3 => k ^= (tail[2] as u32) << 16,
        2 => k ^= (tail[1] as u32) << 8,
        _ => {}
    }
    if !tail.is_empty() {
        k ^= tail[0] as u32;
        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);
        h ^= k;
    }

    h ^= len as u32;

    h ^= h.rotate_right(16);
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h.rotate_right(13);
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h.rotate_right(16);

    h
}
```

This Rust code implements the `htole32` function conditionally based on the target's endianness and replicates the `murmurhash` function as per the C implementation. The `wrapping_*` methods are used to ensure that arithmetic operations wrap around, which is the default behavior in C.