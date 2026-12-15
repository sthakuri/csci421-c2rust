Let's address the issues one by one:

1. The `set_zeroes` function is not available in `core::mem`. We can manually set the values to zero.
2. The `unpack64` and `unpack32` functions expect fixed-size arrays (`[u8; 8]` and `[u8; 4]`), but we are passing slices. We need to ensure we are slicing correctly.
3. The `slice::from_raw_parts_mut` function is unsafe, so we need to find a safer alternative.
4. The `sha1` function is being called twice on the same mutable slice, which causes borrowing issues. We need to ensure that the slices do not overlap.

Here is the corrected code:

### FILE: src/std.rs
```rust
// Constants
pub const SIZE_MAX: usize = !0;
// Function Declarations
pub fn memset(s: &mut [u8], c: i32, n: usize) -> &mut [u8] {
    let byte = c as u8;
    for i in 0..n.min(s.len()) {
        s[i] = byte;
    }
    s
}

pub fn memcpy<'a>(dst: &'a mut [u8], src: &'a [u8], n: usize) -> &'a mut [u8] {
    for i in 0..n.min(dst.len().min(src.len())) {
        dst[i] = src[i];
    }
    dst
}

pub fn strlen(s: &str) -> usize {
    s.chars().count()
}
```

### FILE: src/totp.rs
```rust
// Importing required modules
use crate::std;

// Constants
pub const TOTP_EXPORT: &str = "__attribute__((visibility(\"default\")))";
// Error codes
pub const TOTP_OK: i32 = 0;
pub const TOTP_EBOUNDS: i32 = 1;

// Function Declarations
pub fn hotp(key: &[u8; 64], counter: u64) -> i32 {
    let mut data = [0u8; 8];
    let mut hash = [0u8; 20];
    unpack64(counter, &mut data);
    if hmac_sha1(key, &data, 8, &mut hash) != TOTP_OK {
        return -1;
    }
    let offset = hash[19] & 0xF;
    let p = pack32(&hash[offset as usize..offset as usize + 4].try_into().unwrap()) & 0x7FFFFFFF;
    (p % 1_000_000) as i32
}

pub fn sha1(buf: &mut [u8], len: usize, cap: usize, hash: &mut [u8; 20]) -> i32 {
    // 4.2.1, use k[t/20]
    static K: [u32; 4] = [0x5A827999, 0x6ED9EBA1, 0x8F1BBCDC, 0xCA62C1D6];

    // new_len = after padding
    let new_len = (len + 9 + 63) / 64 * 64; // ceil len+9 to 64 multiple
    if new_len > cap {
        return TOTP_EBOUNDS;
    }

    for i in len..new_len {
        buf[i] = 0;
    }
    buf[len] = 1 << 7;
    unpack64((len * 8) as u64, &mut buf[new_len - 8..new_len].try_into().unwrap());

    // 5.3.1
    let mut h = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];

    // 6.1.2
    for i in 0..(new_len / 64) {
        let mut w = [0u32; 80];
        for t in 0..16 {
            w[t] = pack32(&buf[i * 64 + t * 4..i * 64 + t * 4 + 4].try_into().unwrap());
        }
        for t in 16..80 {
            w[t] = rotl(w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16], 1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];

        for t in 0..80 {
            // 4.1.1 (f function)
            let f = if t < 20 {
                (b & c) ^ (!b & d)
            } else if t < 40 {
                b ^ c ^ d
            } else if t < 60 {
                (b & c) ^ (b & d) ^ (c & d)
            } else {
                b ^ c ^ d
            };

            let T = rotl(a, 5) + f + e + K[t / 20] + w[t];
            e = d;
            d = c;
            c = rotl(b, 30);
            b = a;
            a = T;
        }

        h[0] += a;
        h[1] += b;
        h[2] += c;
        h[3] += d;
        h[4] += e;
    }

    for i in 0..5 {
        unpack32(h[i], &mut hash[i * 4..i * 4 + 4].try_into().unwrap());
    }

    TOTP_OK
}

pub fn from_base32(s: &str, buf: &mut [u8], cap: usize) -> usize {
    let len = s.len();
    if len % 8 != 0 || cap < (len + 1) / 8 * 5 {
        return 0;
    }

    for i in 0..(len / 8) {
        let mut v = [0u8; 8];
        for j in 0..8 {
            let c = s.as_bytes()[i * 8 + j];
            v[j] = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a',
                b'2'..=b'7' => c - b'2' + 26,
                b'=' => 0,
                _ => return 0,
            };
        }

        buf[i * 5] = (v[0] << 3) | (v[1] >> 2);
        buf[i * 5 + 1] = (v[1] << 6) | (v[2] << 1) | (v[3] >> 4);
        buf[i * 5 + 2] = (v[3] << 4) | (v[4] >> 1);
        buf[i * 5 + 3] = (v[4] << 7) | (v[5] << 2) | (v[6] >> 3);
        buf[i * 5 + 4] = (v[6] << 5) | v[7];

        if s.as_bytes()[i * 8 + 2] == b'=' {
            return i * 5 + 1;
        }
        if s.as_bytes()[i * 8 + 4] == b'=' {
            return i * 5 + 2;
        }
        if s.as_bytes()[i * 8 + 5] == b'=' {
            return i * 5 + 3;
        }
        if s.as_bytes()[i * 8 + 7] == b'=' {
            return i * 5 + 4;
        }
    }

    len / 8 * 5
}

pub fn unpack64(x: u64, a: &mut [u8; 8]) {
    let hi = (x >> 32) as u32;
    let lo = x as u32;
    unpack32(hi, &mut a[..4].try_into().unwrap());
    unpack32(lo, &mut a[4..].try_into().unwrap());
}

pub fn pack32(a: &[u8; 4]) -> u32 {
    ((a[0] as u32) << 24) | ((a[1] as u32) << 16) | ((a[2] as u32) << 8) | (a[3] as u32)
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
    if len > 64 {
        return TOTP_EBOUNDS;
    }

    for i in 0..64 {
        buf[i] = key[i] ^ 0x36;
    }
    buf[64..64 + len].copy_from_slice(data);
    if sha1(&mut buf, 64 + len, buf.len(), hash) != TOTP_OK {
        return TOTP_EBOUNDS;
    }

    for i in 0..64 {
        buf[i] = key[i] ^ 0x5C;
    }
    buf[64..64 + 20].copy_from_slice(hash);
    if sha1(&mut buf, 64 + 20, buf.len(), hash) != TOTP_OK {
        return TOTP_EBOUNDS;
    }

    TOTP_OK
}

pub fn rotl(x: u32, n: i32) -> u32 {
    (x << n) | (x >> (32 - n))
}
```

This should resolve the compilation errors and provide a safe, idiomatic Rust translation of the provided C code.