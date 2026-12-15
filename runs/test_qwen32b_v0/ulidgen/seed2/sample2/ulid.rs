// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32ALPHABET: [char; 32] = [
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 
        'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X', 
        'Y', 'Z'
    ];

    let mut rng = StdRng::from_entropy();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = (now.as_secs() * 1000) + (now.subsec_millis() as u64);

    for i in (0..10).rev() {
        ulid[i] = B32ALPHABET[(t % 32) as usize];
        t /= 32;
    }

    let mut same = true;
    for i in 10..ULID_LENGTH {
        ulid[i] = B32ALPHABET[rng.gen::<u8>() as usize % 32];
        if ulid[i] != B32ALPHABET[rng.gen::<u8>() as usize % 32] {
            same = false;
        }
    }

    if same {
        // Increment random part in place
        for i in (10..ULID_LENGTH).rev() {
            if ulid[i] == 'Z' {
                ulid[i] = '0';
            } else {
                ulid[i] = B32ALPHABET[B32ALPHABET.iter().position(|&c| c == ulid[i]).unwrap() + 1];
                break;
            }
        }
    }

    ulid[ULID_LENGTH - 1] = '\0'; // Null terminator
}
