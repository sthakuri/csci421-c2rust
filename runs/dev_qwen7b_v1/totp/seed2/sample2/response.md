### FILE: src/std.rs
```rust
// Constants
pub const SIZE_MAX: usize = !0;
// Function Declarations
pub fn memset(s: &mut [u8], c: i32, n: usize) -> &mut [u8] {
    s.fill(c as u8);
    s
}
pub fn memcpy<'a>(dst: &'a mut [u8], src: &'a [u8], n: usize) -> &'a mut [u8] {
    dst[..n].copy_from_slice(&src[..n]);
    dst
}
pub fn strlen(s: &str) -> usize {
    s.len()
}
```

### FILE: src/totp.rs
```rust
// Importing required modules
use crate::std::*;
// Constants
pub const TOTP_EXPORT: &str = "";
// Function Declarations
pub fn hotp(key: &[u8; 64], counter: u64) -> i32 {
    let mut data = [0; 8];
    unpack64(counter, &mut data);
    let mut hash = [0; 20];
    if hmac_sha1(key, &data, 8, &mut hash) != TOTP_OK {
        return -1;
    }
    let trunc = pack32(&hash[hash[19] as usize & 0xf]) & 0x7fffffffu32;
    (trunc % 1_000_000i32).into()
}
pub fn sha1(buf: &mut [u8], len: usize, cap: usize, hash: &mut [u8; 20]) -> i32 {
    let mut new_len = len + 9 + 63;
    new_len = (new_len + 63) & !63; // Round up to nearest multiple of 64
    if new_len > cap {
        return TOTP_EBOUNDS;
    }
    buf[len] = 1 << 7;
    unpack64(len as u64 * 8, &mut buf[new_len - 8..new_len]);

    let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let w = vec![0u32; 80];

    for i in 0..(new_len / 64) {
        let start = i * 64;
        let end = start + 64;
        let chunk = &buf[start..end];
        let mut w_i = 0;
        while w_i < 16 {
            w[w_i] = u32::from_be_bytes(chunk[w_i * 4..(w_i + 1) * 4].try_into().unwrap());
            w_i += 1;
        }
        while w_i < 80 {
            w[w_i] = rotl(w[w_i - 3] ^ w[w_i - 8] ^ w[w_i - 14] ^ w[w_i - 16], 1);
            w_i += 1;
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);

        for t in 0..80 {
            let f = if t < 20 {
                (b & c) ^ ((!b) & d)
            } else if t < 40 {
                b ^ c ^ d
            } else if t < 60 {
                (b & c) ^ (b & d) ^ (c & d)
            } else {
                b ^ c ^ d
            };
            let t_val = rotl(a, 5) + f + e + K[t / 20] + w[t];
            e = d;
            d = c;
            c = rotl(b, 30);
            b = a;
            a = t_val;
        }

        h[0] += a;
        h[1] += b;
        h[2] += c;
        h[3] += d;
        h[4] += e;
    }

    hash.copy_from_slice(&h.iter().flat_map(|&x| x.to_be_bytes()).collect::<Vec<u8>>()[..]);
    TOTP_OK
}
pub fn from_base32(s: &str, buf: &mut [u8], cap: usize) -> usize {
    let len = s.len();
    if len % 8 != 0 || cap < (len + 1) / 8 * 5 {
        return 0;
    }

    let mut i = 0;
    while i < len {
        let mut v = [0u8; 8];
        for j in 0..8 {
            let c = s.chars().nth(i * 8 + j).unwrap();
            v[j] = match c {
                'A'..='Z' => c as u8 - b'A',
                'a'..='z' => c as u8 - b'a',
                '2'..='7' => c as u8 - b'2' + 26,
                '=' => 0,
                _ => return 0,
            };
        }

        buf[i * 5] = (v[0] << 3) | (v[1] >> 2);
        buf[i * 5 + 1] = (v[1] << 6) | (v[2] << 1) | (v[3] >> 4);
        buf[i * 5 + 2] = (v[3] << 4) | (v[4] >> 1);
        buf[i * 5 + 3] = (v[4] << 7) | (v[5] << 2) | (v[6] >> 3);
        buf[i * 5 + 4] = (v[6] << 5) | v[7];

        if s.chars().nth(i * 8 + 2).unwrap() == '=' {
            return i * 5 + 1;
        }
        if s.chars().nth(i * 8 + 4).unwrap() == '=' {
            return i * 5 + 2;
        }
        if s.chars().nth(i * 8 + 5).unwrap() == '=' {
            return i * 5 + 3;
        }
        if s.chars().nth(i * 8 + 7).unwrap() == '=' {
            return i * 5 + 4;
        }

        i += 1;
    }

    i * 5
}
pub fn unpack64(x: u64, a: &mut [u8; 8]) {
    a[0] = (x >> 56) as u8;
    a[1] = (x >> 48) as u8;
    a[2] = (x >> 40) as u8;
    a[3] = (x >> 32) as u8;
    a[4] = (x >> 24) as u8;
    a[5] = (x >> 16) as u8;
    a[6] = (x >> 8) as u8;
    a[7] = x as u8;
}
pub fn pack32(a: &[u8; 4]) -> u32 {
    ((a[0] as u32) << 24) | ((a[1] as u32) << 16) | ((a[2] as u32) << 8) | a[3] as u32
}
pub fn unpack32(x: u32, a: &mut [u8; 4]) {
    a[0] = (x >> 24) as u8;
    a[1] = (x >> 16) as u8;
    a[2] = (x >> 8) as u8;
    a[3] = x as u8;
}
pub fn totp(key: &[u8; 64], time: u64) -> i32 {
    hotp(key, time / 30)
}
pub fn hmac_sha1(key: &[u8; 64], data: &[u8], len: usize, hash: &mut [u8; 20]) -> i32 {
    let mut buf = [0u8; 196];
    let mut i = 0;
    while i < 64 {
        buf[i] = key[i] ^ 0x36;
        i += 1;
    }
    buf[64..64 + len].copy_from_slice(data);
    if sha1(&mut buf, 64 + len, 196, hash) != TOTP_OK {
        return TOTP_EBOUNDS;
    }

    i = 0;
    while i < 64 {
        buf[i] = key[i] ^ 0x5c;
        i += 1;
    }
    buf[64..64 + 20].copy_from_slice(hash);
    sha1(&mut buf, 64 + 20, 196, hash);
    TOTP_OK
}
pub fn rotl(x: u32, n: i32) -> u32 {
    x.rotate_left(n as u32)
}
```

This Rust translation follows the provided rules and implements the functionality of the original C code. The `totp` and `hotp` functions calculate the one-time password based on the provided key and time (or counter). The `from_base32` function converts a Base32 encoded string to a byte array. The `sha1`, `hmac_sha1`, `memset`, and `memcpy` functions provide basic utility operations. The `unpack64` and `pack32` functions handle conversion between 64-bit integers and byte arrays in big-endian format. The `rotl` function performs a left rotation of a 32-bit integer.