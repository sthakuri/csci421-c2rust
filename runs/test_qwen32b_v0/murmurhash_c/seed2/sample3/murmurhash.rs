use byteorder::{ByteOrder, LittleEndian};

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
    let c1: u32 = 0xcc9e2d51;
    let c2: u32 = 0x1b873593;
    let r1: u32 = 15;
    let r2: u32 = 13;
    let m: u32 = 5;
    let n: u32 = 0xe6546b64;

    let mut h = seed;
    let len = key.len();

    let mut i = 0;
    while i + 4 <= len {
        let mut k = LittleEndian::read_u32(&key[i..i + 4]);

        k = k.wrapping_mul(c1);
        k = k.rotate_left(r1);
        k = k.wrapping_mul(c2);

        h ^= k;
        h = h.rotate_left(r2);
        h = h.wrapping_mul(m).wrapping_add(n);

        i += 4;
    }

    let mut k: u32 = 0;

    // remainder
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
