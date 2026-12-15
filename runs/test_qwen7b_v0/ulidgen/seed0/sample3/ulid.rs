use std::time::{SystemTime, UNIX_EPOCH};

const B32_ALPHABET: &'static str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const ULID_LENGTH: usize = 27;

pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let mut same = true;
    let mut buf = ulid[10..].to_vec();

    if let Ok(duration) = SystemTime::now().duration_since(UNIX_EPOCH) {
        let t = duration.as_secs() * 1000 + duration.subsec_millis() as u64 / 1_000_000;
        for i in (0..10).rev() {
            let index = (t / 32_u64.pow((10 - i) as u32)) % 32;
            if ulid[i] != B32_ALPHABET.chars().nth(index as usize).unwrap() {
                ulid[i] = B32_ALPHABET.chars().nth(index as usize).unwrap();
                same = false;
            }
        }
    } else {
        panic!("Failed to get system time");
    }

    if same {
        loop {
            let mut rnd = [0u8; 16];
            if getrandom::getrandom(&mut rnd).is_err() {
                panic!("Failed to get randomness");
            }

            for byte in rnd.iter_mut() {
                *byte %= 32;
            }

            if !rnd.contains(&26) {
                for i in 0..16 {
                    ulid[10 + i] = B32_ALPHABET.chars().nth(*rnd.get(i).unwrap() as usize).unwrap();
                }
                return;
            }
        }
    } else {
        for byte in buf.iter_mut() {
            *byte = B32_ALPHABET.chars().nth(*byte as usize).unwrap();
        }
        ulid[10..].copy_from_slice(&buf);
    }
}
