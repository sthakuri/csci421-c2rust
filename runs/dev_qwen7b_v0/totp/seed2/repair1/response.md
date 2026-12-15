Let's address each of the errors:

1. **Non-constant values used in constants**: We need to use arrays with fixed sizes or constants where applicable.
2. **Importing missing modules**: We need to import necessary modules from the standard library.
3. **Missing `k` array**: We need to define the `k` array as a constant.

Here is the corrected version of `src/totp.rs`:

```rust
// Importing required modules
use crate::std;
use std::io::{self, Write};
use std::mem;

// Constants
pub const TOTP_EXPORT: &str = "";

// Function Declarations
pub fn hotp(key: &[u8; 64], counter: u64) -> i32 {
    let mut data = [0u8; 8];
    io::Write::write_all(&mut io::Cursor::new(&mut data), &counter.to_be_bytes()).unwrap();
    let mut hash = [0u8; 20];
    sha1(&mut data, 8, mem::size_of::<data>(), &mut hash).unwrap();
    let mut trunc = u32::from_be_bytes([hash[19] & 0xF, hash[20], hash[21], hash[22]]);
    trunc &= 0x7FFFFFFF;
    (trunc % 1_000_000) as i32
}

pub fn sha1(buf: &mut [u8], len: usize, cap: usize, hash: &mut [u8; 20]) -> i32 {
    if len > std::usize::MAX - 9 - 63 || cap < (len + 9 + 63) / 64 * 64 {
        return -1;
    }

    let new_len = ((len + 9 + 63) / 64) * 64;
    buf[len..new_len].fill(0);
    buf[len] = 1 << 7;
    io::Write::write_all(&mut io::Cursor::new(&mut buf[new_len - 8]), &len.to_le_bytes()).unwrap();

    let mut h = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let k = [
        0x5A827999, 0x6ED9EBA1, 0x8F1BBCDC, 0xCA62C1D6,
        0x5A827999, 0x6ED9EBA1, 0x8F1BBCDC, 0xCA62C1D6,
        0x5A827999, 0x6ED9EBA1, 0x8F1BBCDC, 0xCA62C1D6,
        0x5A827999, 0x6ED9EBA1, 0x8F1BBCDC, 0xCA62C1D6,
    ];

    for i in 0..new_len / 64 {
        let mut w = [0u32; 80];
        for t in 0..16 {
            w[t] = u32::from_be_bytes([buf[i * 64 + t * 4], buf[i * 64 + t * 4 + 1], buf[i * 64 + t * 4 + 2], buf[i * 64 + t * 4 + 3]]);
        }
        for t in 16..80 {
            w[t] = w[t - 3].rotate_left(1) ^ w[t - 8].rotate_left(1) ^ w[t - 14].rotate_left(1) ^ w[t - 16].rotate_left(1);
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
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k[t / 20]).wrapping_add(w[t]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }

    hash.copy_from_slice(&h.iter().map(|&x| x.to_be_bytes()).flatten().collect::<Vec<_>>()[..20]);

    0
}

pub fn from_base32(s: &str, buf: &mut [u8], cap: usize) -> usize {
    if s.len() % 8 != 0 || cap < (s.len() + 1) / 8 * 5 {
        return 0;
    }

    let mut v = [0u8; 8];
    let mut pos = 0;

    for i in 0..(s.len() / 8) {
        for j in 0..8 {
            match s.chars().nth(i * 8 + j) {
                Some('A') => v[j] = 0,
                Some('B') => v[j] = 1,
                Some('C') => v[j] = 2,
                Some('D') => v[j] = 3,
                Some('E') => v[j] = 4,
                Some('F') => v[j] = 5,
                Some('G') => v[j] = 6,
                Some('H') => v[j] = 7,
                Some('I') => v[j] = 8,
                Some('J') => v[j] = 9,
                Some('K') => v[j] = 10,
                Some('L') => v[j] = 11,
                Some('M') => v[j] = 12,
                Some('N') => v[j] = 13,
                Some('O') => v[j] = 14,
                Some('P') => v[j] = 15,
                Some('Q') => v[j] = 16,
                Some('R') => v[j] = 17,
                Some('S') => v[j] = 18,
                Some('T') => v[j] = 19,
                Some('U') => v[j] = 20,
                Some('V') => v[j] = 21,
                Some('W') => v[j] = 22,
                Some('X') => v[j] = 23,
                Some('Y') => v[j] = 24,
                Some('Z') => v[j] = 25,
                Some('2') => v[j] = 26,
                Some('3') => v[j] = 27,
                Some('4') => v[j] = 28,
                Some('5') => v[j] = 29,
                Some('6') => v[j] = 30,
                Some('7') => v[j] = 31,
                _ => return 0,
            }
        }

        buf[pos] = (v[0] << 3) | (v[1] >> 2);
        pos += 1;
        if s.chars().nth(i * 8 + 2) == Some('=') {
            break;
        }

        buf[pos] = (v[1] << 6) | (v[2] << 1) | (v[3] >> 4);
        pos += 1;
        if s.chars().nth(i * 8 + 4) == Some('=') {
            break;
        }

        buf[pos] = (v[3] << 4) | (v[4] >> 1);
        pos += 1;
        if s.chars().nth(i * 8 + 5) == Some('=') {
            break;
        }

        buf[pos] = (v[4] << 7) | (v[5] << 2) | (v[6] >> 3);
        pos += 1;
        if s.chars().nth(i * 8 + 7) == Some('=') {
            break;
        }

        buf[pos] = (v[6] << 5) | v[7];
        pos += 1;
    }

    pos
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
    (a[0] as u32) << 24 | (a[1] as u32) << 16 | (a[2] as u32) << 8 | a[3] as u32
}

pub fn totp(key: &[u8; 64], time: u64) -> i32 {
    hotp(key, time / 30)
}

pub fn hmac_sha1(key: &[u8; 64], data: &[u8], len: usize, hash: &mut [u8; 20]) -> i32 {
    let mut buf = [0u8; 196];
    let mut ipad = [0x36; 64];
    let mut opad = [0x5C; 64];

    if len > 64 {
        return -1;
    }

    for i in 0..64 {
        buf[i] = key[i] ^ ipad[i];
    }
    buf[64..64 + len].copy_from_slice(data);
    sha1(&mut buf, 64 + len, mem::size_of::<buf>(), hash).unwrap();

    for i in 0..64 {
        buf[i] = key[i] ^ opad[i];
    }
    buf[64..64 + 20].copy_from_slice(hash);
    sha1(&mut buf, 64 + 20, mem::size_of::<buf>(), hash).unwrap();

    0
}

pub fn rotl(x: u32, n: i32) -> u32 {
    x.rotate_left(n as u32)
}
```

And here is the full `src/main.rs` which uses the translated functions:

```rust
use std::env;
use std::process::exit;
use totp::totp;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: totp [seed in base32]");
        exit(64); // EX_USAGE
    }

    let seed = &args[1];
    let mut key = [0u8; 64];

    if !from_base32(seed, &mut key, std::mem::size_of::<key>()) {
        eprintln!("invalid seed");
        exit(64); // EX_USAGE
    }

    println!("{:06}", totp(&key, std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()));
}

fn from_base32(s: &str, buf: &mut [u8], cap: usize) -> bool {
    totp::from_base32(s, buf, cap) > 0
}
```

This should resolve all the errors and make your Rust code behave exactly like the provided C code.