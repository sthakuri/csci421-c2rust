### FILE: src/std.rs
```rust
// Constants
pub const SIZE_MAX: usize = !0;
// Function Declarations
pub fn memset(s: &mut [u8], c: i32, n: usize) -> &mut [u8] {
    let c = c as u8;
    for i in 0..n.min(s.len()) {
        s[i] = c;
    }
    s
}

pub fn memcpy<'a>(dst: &'a mut [u8], src: &'a [u8], n: usize) -> &'a mut [u8] {
    for i in 0..n.min(dst.len()).min(src.len()) {
        dst[i] = src[i];
    }
    dst
}

pub fn strlen(s: &str) -> usize {
    s.len()
}
```

### FILE: src/totp.rs
```rust
// Importing required modules
use crate::std;
// Constants
pub const TOTP_EXPORT: &str = "__attribute__((visibility(\"default\")))";
// Error Codes
pub const TOTP_OK: i32 = 0;
pub const TOTP_EBOUNDS: i32 = 1;

// Helper Functions
fn unpack64(x: u64, a: &mut [u8; 8]) {
    a[0] = (x >> 56) as u8;
    a[1] = (x >> 48) as u8;
    a[2] = (x >> 40) as u8;
    a[3] = (x >> 32) as u8;
    a[4] = (x >> 24) as u8;
    a[5] = (x >> 16) as u8;
    a[6] = (x >> 8) as u8;
    a[7] = x as u8;
}

fn pack32(a: &[u8; 4]) -> u32 {
    (a[0] as u32) << 24 | (a[1] as u32) << 16 | (a[2] as u32) << 8 | a[3] as u32
}

fn unpack32(x: u32, a: &mut [u8; 4]) {
    a[0] = (x >> 24) as u8;
    a[1] = (x >> 16) as u8;
    a[2] = (x >> 8) as u8;
    a[3] = x as u8;
}

fn rotl(x: u32, n: i32) -> u32 {
    (x << n) | (x >> (32 - n))
}

// Function Implementations
pub fn hotp(key: &[u8; 64], counter: u64) -> i32 {
    let mut data = [0u8; 8];
    unpack64(counter, &mut data);
    let mut hash = [0u8; 20];
    match hmac_sha1(key, &data, 8, &mut hash) {
        TOTP_OK => {
            let offset = (hash[19] & 0xF) as usize;
            let truncated_hash = (pack32(&hash[offset..offset + 4]) & 0x7FFFFFFF) % 1_000_000;
            truncated_hash as i32
        },
        err => err,
    }
}

pub fn totp(key: &[u8; 64], time: u64) -> i32 {
    hotp(key, time / 30)
}

pub fn sha1(buf: &mut [u8], len: usize, cap: usize, hash: &mut [u8; 20]) -> i32 {
    if len > std::SIZE_MAX - 9 - 63 || (len + 9 + 63) / 64 * 64 > cap {
        return TOTP_EBOUNDS;
    }

    let new_len = (len + 9 + 63) / 64 * 64;
    std::memset(&mut buf[len..new_len], 0, new_len - len);
    buf[len] = 1 << 7;
    unpack64((len * 8) as u64, &mut buf[new_len - 8..new_len]);

    let mut h = [0x67452301u32, 0xEFCDAB89u32, 0x98BADCFEu32, 0x10325476u32, 0xC3D2E1F0u32];
    let k = [0x5A827999u32, 0x6ED9EBA1u32, 0x8F1BBCDCu32, 0xCA62C1D6u32];

    for chunk in (0..new_len).step_by(64) {
        let mut w = [0u32; 80];
        for t in 0..16 {
            w[t] = pack32(&buf[chunk + t * 4..chunk + t * 4 + 4]);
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
            let f = if t < 20 {
                (b & c) ^ (!b & d)
            } else if t < 40 {
                b ^ c ^ d
            } else if t < 60 {
                (b & c) ^ (b & d) ^ (c & d)
            } else {
                b ^ c ^ d
            };
            let T = rotl(a, 5) + f + e + k[t / 20] + w[t];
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

    for (i, &value) in h.iter().enumerate() {
        unpack32(value, &mut hash[i * 4..i * 4 + 4]);
    }

    TOTP_OK
}

pub fn hmac_sha1(key: &[u8; 64], data: &[u8], len: usize, hash: &mut [u8; 20]) -> i32 {
    if len > 64 {
        return TOTP_EBOUNDS;
    }

    let mut buf = [0u8; 196];
    for i in 0..64 {
        buf[i] = key[i] ^ 0x36;
    }
    std::memcpy(&mut buf[64..64 + len], data, len);
    if sha1(&mut buf, 64 + len, buf.len(), hash) != TOTP_OK {
        return TOTP_EBOUNDS;
    }

    for i in 0..64 {
        buf[i] = key[i] ^ 0x5C;
    }
    std::memcpy(&mut buf[64..64 + 20], hash, 20);
    sha1(&mut buf, 64 + 20, buf.len(), hash)
}

pub fn from_base32(s: &str, buf: &mut [u8], cap: usize) -> usize {
    if s.len() % 8 != 0 || cap < (s.len() + 1) / 8 * 5 {
        return 0;
    }

    for i in (0..s.len()).step_by(8) {
        let mut v = [0u8; 8];
        for j in 0..8 {
            let c = s.as_bytes()[i + j];
            v[j] = if c >= b'A' && c <= b'Z' {
                c - b'A'
            } else if c >= b'a' && c <= b'z' {
                c - b'a'
            } else if c >= b'2' && c <= b'7' {
                c - b'2' + 26
            } else if c == b'=' {
                0
            } else {
                return 0;
            };
        }

        buf[i / 8 * 5] = (v[0] << 3) | (v[1] >> 2);
        buf[i / 8 * 5 + 1] = (v[1] << 6) | (v[2] << 1) | (v[3] >> 4);
        buf[i / 8 * 5 + 2] = (v[3] << 4) | (v[4] >> 1);
        buf[i / 8 * 5 + 3] = (v[4] << 7) | (v[5] << 2) | (v[6] >> 3);
        buf[i / 8 * 5 + 4] = (v[6] << 5) | v[7];

        if s.as_bytes()[i + 2] == b'=' {
            return i / 8 * 5 + 1;
        }
        if s.as_bytes()[i + 4] == b'=' {
            return i / 8 * 5 + 2;
        }
        if s.as_bytes()[i + 5] == b'=' {
            return i / 8 * 5 + 3;
        }
        if s.as_bytes()[i + 7] == b'=' {
            return i / 8 * 5 + 4;
        }
    }

    s.len() / 8 * 5
}
```