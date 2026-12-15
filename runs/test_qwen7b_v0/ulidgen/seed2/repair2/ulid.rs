// Import statements
use crate::ulidgen;
// Constants
pub const ULID_LENGTH: usize = 27;
// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let mut buf = ulid.iter_mut().skip(10).collect::<Vec<_>>();
    let mut same = true;

    ulid[ULID_LENGTH - 1] = '\0';

    let now = std::time::SystemTime::now();
    let since_the_epoch = now.duration_since(std::time::UNIX_EPOCH).unwrap();
    let t = since_the_epoch.as_secs() * 1000 + since_the_epoch.subsec_millis() as u64 / 1000;

    for i in (0..10).rev() {
        if ulid[i] != B32_ALPHABET.chars().nth((t / 32_u64.pow(i as u32)) as usize).unwrap() {
            ulid[i] = B32_ALPHABET.chars().nth((t / 32_u64.pow(i as u32)) as usize).unwrap();
            same = false;
        }
    }

    if same { // increment random part in place
        for i in (0..16).rev() {
            if *buf[i] == 'Z' {
                *buf[i] = '0';
            } else {
                let s = B32_ALPHABET.find(*buf[i]).unwrap();
                *buf[i] = B32_ALPHABET.chars().nth(s + 1).unwrap();
                return;
            }
        }
        // restart 1ms + a bit later
        std::thread::sleep(std::time::Duration::from_nanos(1_234_567));
        ulidgen_r(ulid);
    } else {
        let mut rnd = [0u8; 16];
        getrandom::getrandom(&mut rnd).expect("Failed to get randomness");
        for i in 0..16 {
            *buf[i] = B32_ALPHABET.chars().nth(rnd[i] as usize % 32).unwrap();
        }
    }
}
