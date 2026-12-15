pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

#[cfg(target_endian = "big")]
fn htole32(v: u32) -> u32 {
    v.to_le()
}

#[cfg(target_endian = "little")]
fn htole32(v: u32) -> u32 {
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

    let l = key.len() / 4;
    let chunks = &key[l * 4..];
    let tail = &key[..l * 4];

    for chunk in chunks.chunks_exact(4) {
        k = u32::from_ne_bytes(chunk.try_into().unwrap());
        k *= C1;
        k = (k.rotate_left(R1) as u32) | (k.rotate_right(32 - R1) as u32);
        k *= C2;

        h ^= k;
        h = (h.rotate_left(R2) as u32) | (h.rotate_right(32 - R2) as u32);
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    match key.len() % 4 {
        3 => k = (k ^ (tail[2] as u32) << 16),
        2 => k = (k ^ (tail[1] as u32) << 8),
        1 => k = (k ^ tail[0] as u32),
        _ => {}
    }

    k *= C1;
    k = (k.rotate_left(R1) as u32) | (k.rotate_right(32 - R1) as u32);
    k *= C2;
    h ^= k;

    h ^= key.len() as u32;

    h = h.wrapping_xor(h.rotate_right(16));
    h = h.wrapping_mul(0x85ebca6b);
    h = h.wrapping_xor(h.rotate_right(13));
    h = h.wrapping_mul(0xc2b2ae35);
    h = h.wrapping_xor(h.rotate_right(16));

    h
}
