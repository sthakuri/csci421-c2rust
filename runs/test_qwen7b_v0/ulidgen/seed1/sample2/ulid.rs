// Import statements
use rand::RngCore;
use std::time::{SystemTime, UNIX_EPOCH};

const B32_ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub const ULID_LENGTH: usize = 27;

// Helper function to convert a number to a base-32 string
fn num_to_b32(mut num: u64, buf: &mut [char; 10]) {
    let mut i = 9;
    loop {
        buf[i] = B32_ALPHABET.chars().nth((num % 32) as usize).unwrap();
        if num < 32 {
            break;
        }
        num /= 32;
        i -= 1;
    }
}

// Function to generate a ULID
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let mut rng = rand::thread_rng();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");

    // Generate timestamp part
    let ts = now.as_secs() * 1000 + now.subsec_millis() as u64 / 1000000;
    num_to_b32(ts, &mut ulid[..10]);

    // Check if the timestamp is the same as before
    let mut same = true;
    for i in 0..10 {
        if ulid[i] != B32_ALPHABET.chars().nth((ts / 32_u64.pow(i as u32)) as usize % 32).unwrap() {
            same = false;
            break;
        }
    }

    if same {
        // Increment random part in place
        let mut buf = ulid[10..].try_into().unwrap();
        loop {
            for i in (0..16).rev() {
                if buf[i] == 'Z' {
                    buf[i] = '0';
                } else {
                    let index = B32_ALPHABET.find(buf[i]).unwrap();
                    buf[i] = B32_ALPHABET.chars().nth(index + 1).unwrap();
                    break;
                }
            }
            if buf.iter().all(|&c| c != '0') {
                break;
            }
        }
    } else {
        // Generate random part
        let mut rnd: [u8; 16] = [0; 16];
        rng.fill_bytes(&mut rnd);
        for i in 0..16 {
            ulid[10 + i] = B32_ALPHABET.chars().nth(rnd[i] as usize % 32).unwrap();
        }
    }
}
