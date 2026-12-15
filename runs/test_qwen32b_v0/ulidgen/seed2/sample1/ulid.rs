// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use std::io::Read;

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: &[char] = &[
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K',
        'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X',
        'Y', 'Z'
    ];

    // Set the last character to null terminator
    ulid[26] = '\0';

    // Get current time in milliseconds since epoch
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = now.as_secs() * 1000 + now.subsec_millis() as u64;

    // Fill the first 10 characters with the timestamp
    let mut same = true;
    for i in (0..10).rev() {
        let c = B32_ALPHABET[(t % 32) as usize];
        if ulid[i] != c {
            ulid[i] = c;
            same = false;
        }
        t /= 32;
    }

    if same {
        // Increment random part in place
        let mut i = 15;
        while i >= 0 && ulid[i] == 'Z' {
            ulid[i] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_millis(1));
            ulidgen_r(ulid);
            return;
        }

        if let Some(pos) = B32_ALPHABET.iter().position(|&x| x == ulid[i]) {
            ulid[i] = B32_ALPHABET[pos + 1];
            return;
        }
        // Else randomize again when we found invalid chars
    }

    // Generate random bytes
    let mut rnd = [0u8; 16];
    getrandom::getrandom(&mut rnd).expect("Failed to generate random bytes");

    // Fill the remaining 16 characters with random values
    for i in 0..16 {
        ulid[10 + i] = B32_ALPHABET[(rnd[i] % 32) as usize];
    }
}
