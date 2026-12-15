use std::time::{SystemTime, UNIX_EPOCH};

const B32_ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub const ULID_LENGTH: usize = 27;

fn encode_digit(digit: u32) -> char {
    B32_ALPHABET.chars().nth(digit as usize).unwrap()
}

fn decode_char(c: char) -> u32 {
    B32_ALPHABET.find(c).unwrap() as u32
}

fn generate_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis()
        / 10
}

fn generate_random_part() -> String {
    let mut rng = rand::thread_rng();
    (0..16)
        .map(|_| encode_digit(rng.gen::<u8>() % 32))
        .collect()
}

fn increment_random_part(random_part: &mut String) {
    for c in random_part.chars().rev() {
        if c == 'Z' {
            continue;
        }
        let new_c = encode_digit((decode_char(c) + 1) % 32);
        *random_part = format!("{}{}", &random_part[..random_part.len() - 1], new_c);
        return;
    }
    // If we reach here, we need to handle overflow
    *random_part = generate_random_part();
}

pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let timestamp = generate_timestamp();
    let mut random_part = generate_random_part();

    let mut ulid_str = ulid.iter_mut().enumerate()
        .filter_map(|(i, c)| match i {
            0..=8 => Some(encode_digit(timestamp / 32_u64.pow((8 - i) as u32))),
            9..=25 => Some(*c),
            26 => None,
            _ => unreachable!(),
        })
        .collect::<String>();

    ulid_str.push_str(&random_part);
    ulid_str.drain(..27).zip(ulid.iter_mut()).for_each(|(c, ulid_char)| *ulid_char = c);
}
