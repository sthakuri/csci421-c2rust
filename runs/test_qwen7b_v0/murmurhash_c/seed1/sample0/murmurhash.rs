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
    let mut k: u32 = 0;

    let len = key.len();
    let l = len / 4;

    let chunks = unsafe { (key.as_ptr() as *const u32).add(l) };
    let tail = unsafe { key.as_ptr().add(len - len % 4) };

    for i in 0..l {
        k = unsafe { chunks.offset(-(i as isize + 1)).read_unaligned() };
        k = k.wrapping_mul(C1);
        k = k.rotate_left(R1).wrapping_add(k);
        k = k.wrapping_mul(C2);

        h ^= k;
        h = h.rotate_left(R2).wrapping_add(h);
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    k = 0;

    match len % 4 {
        3 => {
            k |= unsafe { tail.add(2).read_unaligned() as u32 } << 16;
        },
        2 => {
            k |= unsafe { tail.add(1).read_unaligned() as u32 } << 8;
        },
        1 => {
            k |= unsafe { tail.read_unaligned() as u32 };
        },
        _ => {}
    }

    k = k.wrapping_mul(C1);
    k = k.rotate_left(R1).wrapping_add(k);
    k = k.wrapping_mul(C2);
    h ^= k;

    h ^= len as u32;

    h = h ^ (h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h ^ (h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h ^ (h >> 16);

    h
}
