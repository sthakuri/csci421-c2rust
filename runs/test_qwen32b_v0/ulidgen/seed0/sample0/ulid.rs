// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use std::io::{self, Read};

// Constants
pub const ULID_LENGTH: usize = 27;
const B32_ALPHABET: [char; 32] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 
    'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X', 
    'Y', 'Z'
];

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    // Set the last character to null terminator (not needed in Rust, but for consistency)
    ulid[26] = '\0';

    // Get current time in milliseconds since the epoch
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time error");
    let mut t = now.as_secs() * 1000 + u64::from(now.subsec_millis());

    // Encode the timestamp part
    let mut same = true;
    for i in (0..10).rev() {
        if ulid[i] != B32_ALPHABET[(t % 32) as usize] {
            ulid[i] = B32_ALPHABET[(t % 32) as usize];
            same = false;
        }
        t /= 32;
    }

    // Increment random part if necessary
    if same {
        let mut i = 15;
        while i >= 0 && ulid[10 + i] == 'Z' {
            ulid[10 + i] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_micros(1234));
            return ulidgen_r(ulid);
        } else {
            if let Some(pos) = B32_ALPHABET.iter().position(|&c| c == ulid[10 + i]) {
                ulid[10 + i] = B32_ALPHABET[pos + 1];
                return;
            }
        }
    }

    // Generate random bytes and encode them
    let mut rnd = [0u8; 16];
    getrandom::getrandom(&mut rnd).expect("Failed to generate random numbers");

    for i in 0..16 {
        ulid[10 + i] = B32_ALPHABET[(rnd[i] % 32) as usize];
    }
}
