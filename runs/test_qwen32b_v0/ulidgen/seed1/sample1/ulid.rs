// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use rand::{Rng, thread_rng};

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: &[char; 32] = &[
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K',
        'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X',
        'Y', 'Z'
    ];

    // Clear the ulid buffer
    ulid.fill(' ');

    // Get current time in milliseconds since epoch
    let duration = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = duration.as_secs() * 1000 + u64::from(duration.subsec_millis());

    // Encode the timestamp
    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET[(t % 32) as usize];
        t /= 32;
    }

    // Check if the random part is the same and increment if necessary
    let mut same = true;
    for i in 10..ULID_LENGTH - 1 {
        if ulid[i] != ' ' {
            same = false;
            break;
        }
    }

    if same {
        // Increment random part in place
        let mut i = ULID_LENGTH - 2;
        while i >= 10 && ulid[i] == 'Z' {
            ulid[i] = '0';
            i -= 1;
        }

        if i < 10 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_millis(1));
            ulidgen_r(ulid);
            return;
        }

        if let Some(idx) = B32_ALPHABET.iter().position(|&c| c == ulid[i]) {
            ulid[i] = B32_ALPHABET[idx + 1];
            return;
        }
    }

    // Generate random part
    let mut rng = thread_rng();
    let random_bytes: [u8; 16] = rng.gen();
    for i in 0..16 {
        ulid[i + 10] = B32_ALPHABET[random_bytes[i] as usize % 32];
    }

    ulid[ULID_LENGTH - 1] = '\0'; // Null terminator
}
