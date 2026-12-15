use std::fmt::Write;
use rand::RngCore;
use time::{SystemTime, UNIX_EPOCH};

const B32ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub const ULID_LENGTH: usize = 27;

fn encode_time(time_ms: u64, buffer: &mut [u8; 10]) {
    let mut t = time_ms;
    for i in (0..10).rev() {
        buffer[i] = B32ALPHABET[(t % 32) as usize];
        t /= 32;
    }
}

fn encode_random(rng: &mut impl RngCore, buffer: &mut [u8; 16]) {
    rng.fill_bytes(buffer);
    for b in buffer.iter_mut() {
        *b = B32ALPHABET[*b % 32];
    }
}

pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let now = SystemTime::now();
    let since_epoch = now.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let time_ms = since_epoch.as_secs() * 1000 + since_epoch.subsec_millis() as u64;

    let mut buffer = [0u8; 26];
    encode_time(time_ms, &mut buffer[0..10]);
    encode_random(rand::thread_rng(), &mut buffer[10..26]);

    ulid.copy_from_slice(&buffer.iter().map(|&b| b as char).collect::<Vec<char>>()[..ULID_LENGTH]);
}
