// Import statements
use rand::RngCore;
use std::convert::TryFrom;
use std::time::{SystemTime, UNIX_EPOCH};
use clap::ArgMatches;

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

    let mut buf = ulid.iter_mut().skip(10).collect::<Vec<_>>();
    let mut same = true;

    ulid[26] = '\0';

    let now = SystemTime::now();
    let duration_since_epoch = now.duration_since(UNIX_EPOCH).unwrap();
    let timestamp_ms = duration_since_epoch.as_secs() * 1000 + u64::try_from(duration_since_epoch.subsec_millis()).unwrap() / 1_000_000;

    for i in (0..=9).rev() {
        let digit = (timestamp_ms / 32_u64.pow(i as u32)) % 32;
        if ulid[i] != B32ALPHABET.chars().nth(digit as usize).unwrap() {
            ulid[i] = B32ALPHABET.chars().nth(digit as usize).unwrap();
            same = false;
        }
    }

    if same {             // increment random part in place
        let mut i = 15;
        while i >= 0 && *buf[i] == 'Z' {
            *buf[i] = '0';
            i -= 1;
        }

        if i < 0 {
            // restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::new(0, 1_234_567));
            ulidgen_r(ulid);
            return;
        }

        let index = buf[i].to_digit(32).unwrap();
        if let Some(next_char) = B32ALPHABET.chars().nth(index as usize + 1) {
            *buf[i] = next_char;
            return;
        }
        // else randomize again when we found invalid chars
    }

    let mut rng = rand::thread_rng();
    let random_bytes: [u8; 16] = rng.next_u64().to_le_bytes();
    for byte in random_bytes.iter().take(6) {
        buf.push(B32ALPHABET.chars().nth(*byte as usize % 32).unwrap());
    }

    ulid.copy_from_slice(buf.iter().map(|&c| c).collect::<String>().chars().take(ULID_LENGTH).as_slice());
}
