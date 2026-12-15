// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use std::io;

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

    // Initialize the buffer for the ULID
    ulid.fill('0');
    let mut buf = &mut ulid[10..];

    // Get current time in milliseconds since the epoch
    let t = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards").as_millis() as u64;

    // Encode the timestamp
    let mut same = true;
    for i in (0..10).rev() {
        if ulid[i] != B32_ALPHABET[(t % 32) as usize] {
            ulid[i] = B32_ALPHABET[(t % 32) as usize];
            same = false;
        }
        t /= 32;
    }

    // If the timestamp part is unchanged, increment the random part
    if same {
        let mut i = 15;
        while i >= 0 && buf[i] == 'Z' {
            buf[i] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart with a small delay
            std::thread::sleep(std::time::Duration::from_micros(1234));
            ulidgen_r(ulid);
            return;
        }

        if let Some(pos) = B32_ALPHABET.iter().position(|&c| c == buf[i]) {
            buf[i] = B32_ALPHABET[pos + 1];
            return;
        }
        // Otherwise, randomize again
    }

    // Generate random bytes
    let mut rnd = [0u8; 16];
    if let Err(e) = getrandom::getrandom(&mut rnd) {
        eprintln!("Failed to generate random bytes: {}", e);
        std::process::exit(1);
    }

    // Encode the random bytes
    for i in 0..16 {
        buf[i] = B32_ALPHABET[(rnd[i] % 32) as usize];
    }
}
