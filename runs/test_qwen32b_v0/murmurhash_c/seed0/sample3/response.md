### FILE: src/murmurhash.rs
```rust
use byteorder::{ByteOrder, LittleEndian};

pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

pub fn htole32(v: u32) -> u32 {
    LittleEndian::from_native(v)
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
    let mut i = 0;

    // Process each 4-byte chunk of the key
    while i <= len - 4 {
        k = LittleEndian::read_u32(&key[i..i + 4]);

        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);

        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);

        i += 4;
    }

    k = 0;

    // Handle the last few bytes of the input key
    match len & 3 {
        3 => k ^= (key[i + 2] as u32) << 16,
        2 => k ^= (key[i + 1] as u32) << 8,
        1 => k ^= key[i] as u32,
        _ => {}
    };

    if k != 0 {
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

This Rust code implements the `htole32` function using the `byteorder` crate to handle little-endian conversion. The `murmurhash` function follows the logic of the C implementation, processing the key in 4-byte chunks and handling any remaining bytes. The `wrapping_*` methods are used to ensure that arithmetic operations behave the same way as their unsigned counterparts in C.