// Import statements
use std::time::{SystemTime, UNIX_EPOCH};

const B32ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const ULID_LENGTH: usize = 27;

fn base32_encode(mut num: u64, buf: &mut [char; ULID_LENGTH]) {
    let mut idx = ULID_LENGTH - 1;
    while num > 0 {
        buf[idx] = B32ALPHABET.chars().nth((num % 32) as usize).unwrap();
        num /= 32;
        idx -= 1;
    }
}

fn increment_random_part(buf: &mut [char; ULID_LENGTH]) {
    let mut i = 15;
    while i >= 0 && buf[i] == 'Z' {
        buf[i] = '0';
        i -= 1;
    }
    if i < 0 {
        // Restart 1ms + a bit later
        std::thread::sleep(std::time::Duration::from_millis(1));
        ulidgen_r(buf);
    } else {
        let alphabet_bytes = B32ALPHABET.as_bytes();
        let current_char_index = alphabet_bytes.iter().position(|&x| x == buf[i].as_bytes()[0]).unwrap();
        buf[i] = alphabet_bytes[current_char_index + 1] as char;
    }
}

fn fill_random_part(buf: &mut [char; ULID_LENGTH]) {
    let mut rng = rand::thread_rng();
    for i in 0..16 {
        buf[i + 10] = B32ALPHABET.chars().nth(rng.gen_range(0..32)).unwrap();
    }
}

// Function Definitions
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let now = SystemTime::now();
    let since_epoch = now.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut timestamp = since_epoch.as_secs() * 1000 + since_epoch.subsec_millis() as u64;

    base32_encode(timestamp, ulid);

    if ulid.iter().all(|&c| c == ulid[0]) {
        increment_random_part(ulid);
    } else {
        fill_random_part(ulid);
    }
}
