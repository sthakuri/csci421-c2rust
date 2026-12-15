// Importing required modules
use crate::{std, utils};
// Constants
pub const TOTP_EXPORT: &str = "__attribute__((visibility(\"default\")))";
pub const K: [u32; 5] = [0x5A827999, 0x6ED9EBA1, 0x8F1BBCDC, 0xCA62C1D6, 0xC3D2E1F0];
pub const TOTP_OK: i32 = 0;
pub const TOTP_EBOUNDS: i32 = -1;
// Function Declarations
pub fn hotp(key: &[u8; 64], counter: u64) -> i32 {
    let mut data = [0u8; 8];
    utils::unpack64(counter, &mut data);
    let mut hash = [0u8; 20];
    utils::hmac_sha1(key, &data, 8, &mut hash);
    let trunc = utils::pack32(&hash[hash[19] as usize & 0xF]) & 0x7FFFFFFF;
    (trunc % 1_000_000) as i32
}
pub fn sha1(buf: &mut [u8], len: usize, cap: usize, hash: &mut [u8; 20]) -> i32 {
    if len > cap || cap < 20 {
        return TOTP_EBOUNDS;
    }
    let mut message = vec![0u8; len + 9 + 63];
    message[..len].copy_from_slice(buf);
    message[len] = 1 << 7;
    std::unpack64(len as u64 * 8, &mut message[len + 9..]);
    message.resize((message.len() + 63) & !63, 0); // Round up to nearest multiple of 64

    let mut h = [0x67452301u32, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    for chunk in message.chunks_exact_mut(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = std::pack32(&chunk[i * 4..]);
        }
        for i in 16..80 {
            w[i] = std::rotl(w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16], 1);
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let f = match i {
                0..=19 => (b & c) ^ (!b & d),
                20..=39 => b ^ c ^ d,
                40..=59 => (b & c) ^ (b & d) ^ (c & d),
                _ => b ^ c ^ d,
            };
            let T = std::rotl(a, 5) + f + e + K[i / 20] + w[i];
            e = d;
            d = c;
            c = std::rotl(b, 30);
            b = a;
            a = T;
        }

        h[0] += a; h[1] += b; h[2] += c; h[3] += d; h[4] += e;
    }

    for i in 0..5 {
        std::unpack32(h[i], &mut hash[i * 4]);
    }
    TOTP_OK
}
pub fn from_base32(s: &str, buf: &mut [u8], cap: usize) -> usize {
    if s.len() % 8 != 0 {
        return 0;
    }
    if cap < (s.len() + 1) / 8 * 5 {
        return 0;
    }

    for i in 0..s.len() / 8 {
        let mut v = [0u8; 8];
        for j in 0..8 {
            let c = s.chars().nth(i * 8 + j).unwrap();
            v[j] = match c {
                '=' => 0,
                'A'..='Z' => c as u8 - b'A',
                'a'..='z' => c as u8 - b'a',
                '2'..='7' => c as u8 - b'2' + 26,
                _ => return 0,
            };
        }

        buf[i * 5] = (v[0] << 3) | (v[1] >> 2);
        buf[i * 5 + 1] = (v[1] << 6) | (v[2] << 1) | (v[3] >> 4);
        buf[i * 5 + 2] = (v[3] << 4) | (v[4] >> 1);
        buf[i * 5 + 3] = (v[4] << 7) | (v[5] << 2) | (v[6] >> 3);
        buf[i * 5 + 4] = (v[6] << 5) | v[7];

        if s.chars().nth(i * 8 + 2).unwrap_or('=') == '=' {
            return i * 5 + 1;
        }
        if s.chars().nth(i * 8 + 4).unwrap_or('=') == '=' {
            return i * 5 + 2;
        }
        if s.chars().nth(i * 8 + 5).unwrap_or('=') == '=' {
            return i * 5 + 3;
        }
        if s.chars().nth(i * 8 + 7).unwrap_or('=') == '=' {
            return i * 5 + 4;
        }
    }

    s.len() / 8 * 5
}
pub fn hmac_sha1(key: &[u8; 64], data: &[u8], len: usize, hash: &mut [u8; 20]) -> i32 {
    if len > 64 {
        return TOTP_EBOUNDS;
    }

    let mut buf = [0u8; 196];
    for i in 0..64 {
        buf[i] = key[i] ^ 0x36;
    }
    buf[64..64 + len].copy_from_slice(data);
    sha1(&mut buf, 64 + len, 196, hash);

    for i in 0..64 {
        buf[i] = key[i] ^ 0x5C;
    }
    buf[64..64 + 20].copy_from_slice(hash);
    sha1(&mut buf, 64 + 20, 196, hash);

    TOTP_OK
}
pub fn totp(key: &[u8; 64], time: u64) -> i32 {
    hotp(key, time / 30)
}
