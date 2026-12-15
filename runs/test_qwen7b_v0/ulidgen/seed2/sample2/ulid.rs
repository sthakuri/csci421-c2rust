use std::time::{SystemTime, UNIX_EPOCH};

const ULID_ALPHABET: &'static str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const ULID_LENGTH: usize = 27;

fn encode_to_ulid(time: u64, random_part: &[u8]) -> String {
    let mut encoded_time: String = time.to_string().chars().map(|c| ULID_ALPHABET.chars().nth(c.to_digit(10).unwrap() as usize).unwrap()).collect();
    encoded_time.reverse();
    
    let mut encoded_random: String = random_part.iter().map(|&byte| ULID_ALPHABET.chars().nth(byte as usize % 32).unwrap()).collect();
    
    format!("{}{}", encoded_time, encoded_random).chars().take(ULID_LENGTH).collect()
}

fn next_valid_random(random_part: &mut [u8]) {
    let mut i = random_part.len() - 1;
    while i >= 0 && random_part[i] == ULID_ALPHABET.bytes().position(|b| b == b'Z').unwrap() as u8 {
        random_part[i] = 0;
        i -= 1;
    }
    
    if i < 0 {
        return;
    }
    
    let new_char = ULID_ALPHABET.chars().nth((random_part[i] as usize + 1) % 32).unwrap();
    random_part[i] = new_char as u8;
}

pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let now = SystemTime::now();
    let since_epoch = now.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let timestamp = since_epoch.as_secs() * 1000 + since_epoch.subsec_millis() as u64 / 1_000_000;

    let mut random_part = [0u8; 16];
    rand::thread_rng().fill(&mut random_part);

    let mut encoded_ulid = encode_to_ulid(timestamp, &random_part);

    while encoded_ulid.is_empty() || encoded_ulid.len() > ULID_LENGTH {
        next_valid_random(&mut random_part);
        encoded_ulid = encode_to_ulid(timestamp, &random_part);
    }

    ulid.copy_from_slice(encoded_ulid.chars().map(|c| c).collect::<Vec<char>>().as_slice());
}
