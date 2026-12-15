use rand::RngCore;

const B32_ALPHABET: &'static str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const ULID_LENGTH: usize = 27;

pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let mut rng = rand::thread_rng();
    let mut current_time_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;

    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET.chars().nth((current_time_ms / 32_u64.pow(i as u32)) as usize % 32).unwrap();
    }

    if ulid.iter().all(|&c| c == ulid[0]) {
        loop {
            let mut random_part = [0u8; 16];
            rng.fill_bytes(&mut random_part);

            for i in 0..16 {
                ulid[i + 10] = B32_ALPHABET.chars().nth(random_part[i] as usize % 32).unwrap();
            }

            if !ulid.iter().skip(10).all(|&c| c == ulid[10]) {
                break;
            }
        }
    } else {
        let mut random_part = [0u8; 16];
        rng.fill_bytes(&mut random_part);

        for i in 0..16 {
            ulid[i + 10] = B32_ALPHABET.chars().nth(random_part[i] as usize % 32).unwrap();
        }
    }
}
