// Import statements
use crate::{ULID_LENGTH};
use rand::Rng;
use std::time::{SystemTime, UNIX_EPOCH};

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

    let mut buf = ulid[10..].to_vec();
    let mut same = true;

    if let Ok(duration) = SystemTime::now().duration_since(UNIX_EPOCH) {
        let t = duration.as_secs() * 1000 + duration.subsec_millis() as u64 / 1000000;

        for i in (0..10).rev() {
            let digit = t % 32;
            if ulid[i] != B32_ALPHABET.chars().nth(digit as usize).unwrap() {
                ulid[i] = B32_ALPHABET.chars().nth(digit as usize).unwrap();
                same = false;
            }
            t /= 32;
        }

        if same {
            for i in (0..16).rev() {
                if buf[i] == 'Z' {
                    buf[i] = '0';
                } else {
                    let index = B32_ALPHABET.find(buf[i]).unwrap();
                    buf[i] = B32_ALPHABET.chars().nth(index + 1).unwrap();
                    return;
                }
            }

            // Restart with a delay
            std::thread::sleep(std::time::Duration::from_nanos(1_234_567));
            ulidgen_r(ulid);
            return;
        }
    } else {
        panic!("Failed to get system time");
    }

    let mut rng = rand::thread_rng();
    for i in 0..16 {
        let index = rng.gen_range(0..B32_ALPHABET.len());
        buf[i] = B32_ALPHABET.chars().nth(index).unwrap();
    }

    ulid[10..].copy_from_slice(&buf);
}
