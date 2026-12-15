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

    // Fill the ULID with null characters initially
    ulid.fill('\0');

    // Get current time in milliseconds since epoch
    let now = SystemTime::now();
    let duration = now.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = duration.as_secs() * 1000 + duration.subsec_millis() as u64;

    // Encode the timestamp part
    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET[(t % 32) as usize];
        t /= 32;
    }

    // Generate random part
    let mut rng = rand::thread_rng();
    let mut same = true;
    for i in 10..ULID_LENGTH - 1 {
        ulid[i] = B32_ALPHABET[rng.gen_range(0..32)];
        if ulid[i] != B32_ALPHABET[rng.gen_range(0..32)] {
            same = false;
        }
    }

    // Increment random part if necessary
    if same {
        let mut i = ULID_LENGTH - 2;
        while i >= 10 && ulid[i] == 'Z' {
            ulid[i] = '0';
            i -= 1;
        }
        if i >= 10 {
            let index = B32_ALPHABET.iter().position(|&c| c == ulid[i]).unwrap();
            ulid[i] = B32_ALPHABET[index + 1];
        } else {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_micros(1234));
            ulidgen_r(ulid);
            return;
        }
    }

    // Null-terminate the string
    ulid[ULID_LENGTH - 1] = '\0';
}
