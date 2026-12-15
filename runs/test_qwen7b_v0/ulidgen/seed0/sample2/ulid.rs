// Import statements
use std::env;
use std::fs::File;
use std::io::{self, BufRead, Write};
use std::os::unix::process::CommandExt;
use std::time::{SystemTime, UNIX_EPOCH};

// Constants
pub const ULID_LENGTH: usize = 27;

// Helper function to get current time in milliseconds
fn get_current_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs()
        * 1000
        + SystemTime::now()
            .subsec_millis() as u64
}

// Helper function to encode a number to base32
fn encode_to_base32(mut num: u64, buf: &mut [char; ULID_LENGTH]) {
    static BASE32_ALPHABET: &'static str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let alphabet_chars = BASE32_ALPHABET.chars().collect::<Vec<_>>();

    for i in (0..ULID_LENGTH).rev() {
        buf[i] = alphabet_chars[(num % 32) as usize];
        num /= 32;
    }
}

// Function Definitions
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let mut buf = [' '; ULID_LENGTH];
    let mut same = true;

    let current_time_ms = get_current_time_ms();
    encode_to_base32(current_time_ms, &mut buf[0..10]);

    if same { // Increment random part in place
        let mut i = 15;
        while i >= 0 && buf[i] == 'Z' {
            buf[i] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_nanos(1_234_567));
            ulidgen_r(ulid);
            return;
        }

        let alphabet_index = buf[i].to_digit(32).unwrap() as usize + 1;
        if alphabet_index < BASE32_ALPHABET.len() {
            buf[i] = BASE32_ALPHABET.chars().nth(alphabet_index).unwrap();
            return;
        }

        // Randomize again when we found invalid chars
    }

    let mut rng = rand::thread_rng();
    for i in 0..16 {
        buf[10 + i] = BASE32_ALPHABET.chars().nth(rng.gen_range(0..BASE32_ALPHABET.len())).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ulidgen_r() {
        let mut ulid = [' '; ULID_LENGTH];
        ulidgen_r(&mut ulid);
        assert_eq!(ulid.len(), ULID_LENGTH);
        println!("Generated ULID: {}", ulid.iter().collect::<String>());
    }
}
