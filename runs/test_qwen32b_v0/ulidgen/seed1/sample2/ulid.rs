// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use rand::Rng;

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

    // Initialize the buffer for the random part
    let mut rnd = [0u8; 16];

    // Fill the buffer with random bytes
    rand::thread_rng().fill(&mut rnd);

    // Get current time in milliseconds since the epoch
    let duration = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = duration.as_secs() * 1000 + u64::from(duration.subsec_millis());

    // Encode the timestamp part
    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET[(t % 32) as usize];
        t /= 32;
    }

    // Encode the random part
    for i in 0..16 {
        ulid[10 + i] = B32_ALPHABET[(rnd[i] % 32) as usize];
    }

    // Null terminator is not needed in Rust strings, but we set it for completeness
    ulid[26] = '\0';
}
