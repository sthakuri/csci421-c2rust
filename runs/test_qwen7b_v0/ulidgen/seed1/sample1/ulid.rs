// Import statements
use crate::ulidgen;

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Definitions
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32ALPHABET: &'static str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

    let mut buf = ulid.iter_mut().skip(10).collect::<Vec<_>>();
    let mut same = true;

    let mut now = std::time::SystemTime::now();
    if let Ok(duration) = now.duration_since(std::time::UNIX_EPOCH) {
        let t = duration.as_secs() * 1000 + duration.subsec_millis() as u64 / 1000000;
        for i in (0..10).rev() {
            let digit = (t / 32_u64.pow(i as u32)) % 32;
            if ulid[i] != B32ALPHABET.chars().nth(digit as usize).unwrap() {
                ulid[i] = B32ALPHABET.chars().nth(digit as usize).unwrap();
                same = false;
            }
        }
    } else {
        panic!("Failed to get system time");
    }

    if same {
        // Increment random part in place
        let mut i = 15;
        while i >= 0 && buf[i] == 'Z' {
            buf[i] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_nanos(1234567));
            ulidgen_r(ulid);
            return;
        }

        let s = B32ALPHABET.find(buf[i]).unwrap();
        if let Some(next_char) = B32ALPHABET.get(s + 1..=s + 1) {
            buf[i] = next_char.chars().next().unwrap();
            return;
        }

        // Randomize again when we found invalid chars
        ulidgen_r(ulid);
    }

    let mut rnd = [0u8; 16];  // Use 16 bytes for easier encoding
    if getrandom::getrandom(&mut rnd).is_err() {
        panic!("Failed to get randomness");
    }

    for byte in rnd.iter_mut() {
        *byte = B32ALPHABET.chars().nth((*byte % 32) as usize).unwrap() as u8 as char;
    }

    for (i, char_ref) in buf.iter_mut().enumerate() {
        *char_ref = rnd[i];
    }
}
