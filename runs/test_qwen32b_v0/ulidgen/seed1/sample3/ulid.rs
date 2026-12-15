// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use rand::{Rng, SeedableRng};
use rand::rngs::SmallRng;

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: [char; 32] = [
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K',
        'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X',
        'Y', 'Z'
    ];

    let mut rng = SmallRng::from_entropy();
    let mut same = true;

    // Get current time in milliseconds since the epoch
    let duration = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = duration.as_secs() * 1000 + duration.subsec_millis() as u64;

    // Fill the first 10 characters with the timestamp encoded in base32
    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET[(t % 32) as usize];
        t /= 32;
        if ulid[i] != B32_ALPHABET[(t % 32) as usize] {
            same = false;
        }
    }

    if same {
        // Increment random part in place
        let mut i = 15;
        while i >= 0 && ulid[i + 10] == 'Z' {
            ulid[i + 10] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_millis(1));
            ulidgen_r(ulid);
            return;
        }

        ulid[i + 10] = B32_ALPHABET[B32_ALPHABET.iter().position(|&c| c == ulid[i + 10]).unwrap() + 1];
        return;
    }

    // Generate random bytes and encode them in base32
    let random_bytes: [u8; 16] = rng.gen();
    for i in 0..16 {
        ulid[i + 10] = B32_ALPHABET[random_bytes[i] as usize % 32];
    }

    ulid[26] = '\0'; // Null-terminate the string
}
