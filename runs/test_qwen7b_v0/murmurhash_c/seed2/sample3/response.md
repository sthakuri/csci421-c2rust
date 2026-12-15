### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

#[cfg(target_endian = "big")]
fn htole32(value: u32) -> u32 {
    value.swap_bytes()
}

#[cfg(target_endian = "little")]
fn htole32(value: u32) -> u32 {
    value
}

fn mix(k: u32) -> u32 {
    let c1: u32 = 0xcc9e2d51;
    let c2: u32 = 0x1b873593;
    let r1: u32 = 15;
    let r2: u32 = 13;
    let m: u32 = 5;
    let n: u32 = 0xe6546b64;

    let mut k = k * c1;
    k = k.rotate_left(r1) ^ (k >> (32 - r1));
    k = k * c2;

    k
}

fn fmix(h: u32, length: u32) -> u32 {
    let c1: u32 = 0xcc9e2d51;
    let c2: u32 = 0x1b873593;

    let mut h = h ^ (length * c1);
    h = h.rotate_left(15) ^ (h >> 10);
    h = h * 5 + 0xe6546b64;
    h = h.rotate_left(13) ^ (h >> 16);

    h
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    let mut h: u32 = seed;
    let len: u32 = key.len() as u32;
    let nblocks: u32 = len / 4;

    for i in 0..nblocks {
        let k: u32 = u32::from_le_bytes([key[(i * 4) as usize],
                                       key[(i * 4 + 1) as usize],
                                       key[(i * 4 + 2) as usize],
                                       key[(i * 4 + 3) as usize]]);
        
        h ^= mix(k);
        h = h.rotate_left(13) ^ (h >> 7);
        h = h * 5 + 0xe6546b64;
    }

    let mut k: u32 = 0;
    match len % 4 {
        3 => {
            k |= (key[(nblocks * 4) as usize] as u32) << 16;
            k |= (key[(nblocks * 4 + 1) as usize] as u32) << 8;
            k |= key[(nblocks * 4 + 2) as usize] as u32;
        },
        2 => {
            k |= (key[(nblocks * 4) as usize] as u32) << 16;
            k |= key[(nblocks * 4 + 1) as usize] as u32;
        },
        1 => {
            k |= key[(nblocks * 4) as usize] as u32;
        },
        _ => {}
    }

    h ^= mix(k);
    h = fmix(h, len);

    h
}
```